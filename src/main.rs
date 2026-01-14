mod api;
mod config;
mod domain;
mod events;
mod repository;
mod service;
mod workers;

use anyhow::Result;
use config::Config;
use std::sync::Arc;
use tracing::{info, error};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

#[tokio::main]
async fn main() -> Result<()> {

    dotenv::dotenv().ok();

    // Initialize tracing
    tracing_subscriber::registry()
        .with(EnvFilter::from_default_env())
        .with(tracing_subscriber::fmt::layer().json())
        .init();

    info!("Starting Event OMS Backend");

    // Load configuration
    let config = Config::load()?;
    info!("Configuration loaded: {:?}", config);

    // Initialize database connection pool
    let db_pool = sqlx::PgPool::connect(&config.database.url).await?;
    info!("Database connection pool initialized");

    // Run migrations
    sqlx::migrate!("./migrations").run(&db_pool).await?;
    info!("Database migrations completed");

    // Initialize repositories
    let order_repo = Arc::new(repository::PostgresOrderRepository::new(db_pool.clone()));
    let outbox_repo = Arc::new(repository::PostgresOutboxRepository::new(db_pool.clone()));

    // Initialize event publisher
    let event_publisher = Arc::new(events::KafkaEventPublisher::new(config.events.clone()).await?);

    // Initialize services
    let order_service = service::OrderService::new(
        order_repo.clone(),
        outbox_repo.clone(),
        event_publisher.clone(),
    );

    // Start background workers
    let outbox_worker = workers::OutboxWorker::new(
        outbox_repo,
        event_publisher,
        config.workers.outbox_poll_interval,
    );
    let worker_handle = tokio::spawn(async move {
        outbox_worker.run().await;
    });

    // Start API server
    let api_handle = tokio::spawn(async move {
        if let Err(e) = api::start_server(config.api, order_service).await {
            error!("API server error: {}", e);
        }
    });

    // Wait for either task to complete (or fail)
    tokio::select! {
        result = api_handle => {
            if let Err(e) = result {
                error!("API server task failed: {}", e);
            }
        }
        result = worker_handle => {
            if let Err(e) = result {
                error!("Outbox worker task failed: {}", e);
            }
        }
    }

    Ok(())
}

