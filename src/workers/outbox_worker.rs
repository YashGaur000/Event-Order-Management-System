use crate::events::EventPublisher;
use crate::repository::{OutboxRepository, OutboxEvent};
use std::sync::Arc;
use std::time::Duration;
use tracing::{error, info, warn};

/// Background worker that processes events from the transactional outbox
/// 
/// This worker:
/// 1. Polls the outbox table for pending events
/// 2. Publishes events to the message broker
/// 3. Marks events as dispatched
/// 
/// This ensures reliable event delivery even if the broker is temporarily unavailable.
pub struct OutboxWorker {
    outbox_repo: Arc<dyn OutboxRepository>,
    event_publisher: Arc<dyn EventPublisher>,
    poll_interval: Duration,
}

impl OutboxWorker {
    pub fn new(
        outbox_repo: Arc<dyn OutboxRepository>,
        event_publisher: Arc<dyn EventPublisher>,
        poll_interval: Duration,
    ) -> Self {
        Self {
            outbox_repo,
            event_publisher,
            poll_interval,
        }
    }

    /// Runs the outbox worker in an infinite loop
    pub async fn run(&self) {
        info!("Outbox worker started");

        loop {
            match self.process_pending_events().await {
                Ok(count) => {
                    if count > 0 {
                        info!("Processed {} pending events", count);
                    }
                }
                Err(e) => {
                    error!("Error processing outbox events: {}", e);
                }
            }

            tokio::time::sleep(self.poll_interval).await;
        }
    }

    /// Processes pending events from the outbox
    async fn process_pending_events(&self) -> anyhow::Result<usize> {
        // Fetch pending events (batch size: 100)
        let events = self.outbox_repo.find_pending(100).await?;

        if events.is_empty() {
            return Ok(0);
        }

        let mut processed = 0;

        for event in events {
            match self.publish_event(&event).await {
                Ok(()) => {
                    // Mark as dispatched
                    if let Err(e) = self.outbox_repo.mark_dispatched(event.id).await {
                        warn!("Failed to mark event {} as dispatched: {}", event.id, e);
                    } else {
                        processed += 1;
                        info!("Published and dispatched event: {} ({})", event.id, event.event_type);
                    }
                }
                Err(e) => {
                    error!(
                        "Failed to publish event {} ({}): {}",
                        event.id, event.event_type, e
                    );
                    // Event remains in outbox for retry
                }
            }
        }

        Ok(processed)
    }

    /// Publishes a single event to the message broker
    async fn publish_event(&self, event: &OutboxEvent) -> anyhow::Result<()> {
        self.event_publisher
            .publish(&event.event_type, event.payload.clone())
            .await
    }
}

