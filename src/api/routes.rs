use crate::api::handlers;
use crate::api::middleware;
use crate::config::ApiConfig;
use crate::service::OrderService;
use axum::{
    routing::{get, patch, post},
    Router,
};
use std::sync::Arc;
use tower::ServiceBuilder;
use tower_http::{cors::CorsLayer, trace::TraceLayer};

pub async fn start_server(config: ApiConfig, order_service: OrderService) -> anyhow::Result<()> {
    let app_state = AppState {
        order_service: Arc::new(order_service),
    };

    let app = Router::new()
        .route("/health", get(health_check))
        .route("/orders", post(handlers::create_order))
        .route("/orders/:order_id", get(handlers::get_order))
        .route("/orders/:order_id/status", patch(handlers::update_order_status))
        .layer(
            ServiceBuilder::new()
                .layer(TraceLayer::new_for_http())
                .layer(CorsLayer::permissive())
                .layer(axum::middleware::from_fn(middleware::logging))
                .layer(axum::middleware::from_fn(middleware::auth)),
        )
        .with_state(app_state);

    let addr = format!("{}:{}", config.host, config.port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    
    tracing::info!("API server listening on {}", addr);
    
    axum::serve(listener, app).await?;
    
    Ok(())
}

async fn health_check() -> &'static str {
    "OK"
}

#[derive(Clone)]
pub struct AppState {
    pub order_service: Arc<OrderService>,
}


