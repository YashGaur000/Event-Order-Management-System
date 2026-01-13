use async_trait::async_trait;
use crate::config::EventsConfig;
use serde_json::Value;
use std::sync::Arc;
use tracing::info;

/// Trait for publishing events to a message broker
/// 
/// This abstraction allows us to swap implementations (Kafka, RabbitMQ, etc.)
/// and keeps the service layer decoupled from messaging details.
#[async_trait]
pub trait EventPublisher: Send + Sync {
    /// Publishes an event to the message broker
    async fn publish(&self, event_type: &str, payload: Value) -> anyhow::Result<()>;
}

/// Kafka implementation of EventPublisher
/// 
/// Note: This is a simplified implementation. In production, you'd use
/// a proper Kafka client library like rdkafka.
pub struct KafkaEventPublisher {
    config: EventsConfig,
    // In production, this would be a Kafka producer
    // For now, we'll use an in-memory channel as a placeholder
    // Real implementation would use rdkafka::producer::FutureProducer
}

impl KafkaEventPublisher {
    pub async fn new(config: EventsConfig) -> anyhow::Result<Self> {
        info!("Initializing Kafka event publisher: {}", config.broker_url);
        // In production, initialize Kafka producer here
        Ok(Self { config })
    }
}

#[async_trait]
impl EventPublisher for KafkaEventPublisher {
    async fn publish(&self, event_type: &str, payload: Value) -> anyhow::Result<()> {
        let topic = format!("{}.{}", self.config.topic_prefix, event_type);
        
        info!(
            "Publishing event to topic {}: {}",
            topic,
            serde_json::to_string(&payload)?
        );

        // In production, this would use rdkafka to publish:
        // producer.send(Record::new(&topic, key, payload), ...).await?;
        
        // For now, we'll just log it
        // In a real implementation, you'd use:
        // use rdkafka::producer::{FutureProducer, FutureRecord};
        // let record = FutureRecord::to(&topic)
        //     .key(&order_id.to_string())
        //     .payload(&serde_json::to_string(&payload)?);
        // self.producer.send(record, Duration::from_secs(0)).await?;

        Ok(())
    }
}

/// In-memory event publisher for testing
pub struct InMemoryEventPublisher {
    events: Arc<async_channel::Sender<(String, Value)>>,
}

impl InMemoryEventPublisher {
    pub fn new() -> (Self, async_channel::Receiver<(String, Value)>) {
        let (sender, receiver) = async_channel::unbounded();
        (Self { events: Arc::new(sender) }, receiver)
    }
}

#[async_trait]
impl EventPublisher for InMemoryEventPublisher {
    async fn publish(&self, event_type: &str, payload: Value) -> anyhow::Result<()> {
        self.events.send((event_type.to_string(), payload)).await?;
        Ok(())
    }
}

