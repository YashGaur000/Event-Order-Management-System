use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub api: ApiConfig,
    pub database: DatabaseConfig,
    pub events: EventsConfig,
    pub workers: WorkersConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiConfig {
    pub host: String,
    pub port: u16,
    pub jwt_secret: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseConfig {
    pub url: String,
    pub max_connections: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventsConfig {
    pub broker_url: String,
    pub topic_prefix: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkersConfig {
    pub outbox_poll_interval: Duration,
}

impl Config {
    pub fn load() -> anyhow::Result<Self> {
        let config = config::Config::builder()
            .add_source(config::Environment::with_prefix("OMS"))
            .set_default("api.host", "0.0.0.0")?
            .set_default("api.port", 8080)?
            .set_default("api.jwt_secret", "change-me-in-production")?
            .set_default("database.url", "postgresql://postgres:postgres1.@localhost:5432/eventoms")?
            .set_default("database.max_connections", 10)?
            .set_default("events.broker_url", "localhost:9092")?
            .set_default("events.topic_prefix", "oms")?
            .set_default("workers.outbox_poll_interval_secs", 5)?
            .build()?;

        // Parse duration from seconds (Duration doesn't deserialize directly)
        let secs: u64 = config.get("workers.outbox_poll_interval_secs")?;
        
        Ok(Config {
            api: ApiConfig {
                host: config.get("api.host")?,
                port: config.get("api.port")?,
                jwt_secret: config.get("api.jwt_secret")?,
            },
            database: DatabaseConfig {
                url: config.get("database.url")?,
                max_connections: config.get("database.max_connections")?,
            },
            events: EventsConfig {
                broker_url: config.get("events.broker_url")?,
                topic_prefix: config.get("events.topic_prefix")?,
            },
            workers: WorkersConfig {
                outbox_poll_interval: Duration::from_secs(secs),
            },
        })
    }
}

