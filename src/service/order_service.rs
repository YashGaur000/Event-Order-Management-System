use crate::domain::{
    DomainEvent, Order, OrderCreatedEvent, OrderConfirmedEvent, OrderCancelledEvent,
    OrderShippedEvent, OrderState,
};
use crate::events::EventPublisher;
use crate::repository::{OrderRepository, OutboxRepository, OutboxEvent};
use anyhow::Result;
use std::sync::Arc;
use uuid::Uuid;

/// Service layer for order operations
/// 
/// This service orchestrates domain logic, persistence, and event publishing.
/// It ensures transactional consistency between order persistence and event outbox.
pub struct OrderService {
    order_repo: Arc<dyn OrderRepository>,
    outbox_repo: Arc<dyn OutboxRepository>,
    event_publisher: Arc<dyn EventPublisher>,
}

impl OrderService {
    pub fn new(
        order_repo: Arc<dyn OrderRepository>,
        outbox_repo: Arc<dyn OutboxRepository>,
        event_publisher: Arc<dyn EventPublisher>,
    ) -> Self {
        Self {
            order_repo,
            outbox_repo,
            event_publisher,
        }
    }

    /// Creates a new order with idempotency support
    /// 
    /// If an order with the same idempotency_key exists, returns the existing order.
    /// Otherwise, creates a new order and emits an OrderCreatedEvent.
    /// 
    /// Uses a transaction to ensure atomicity: order and outbox event are saved together.
    pub async fn create_order(
        &self,
        idempotency_key: Uuid,
        items: Vec<crate::domain::OrderItem>,
    ) -> Result<Order> {
        // Check for existing order with same idempotency key
        if let Some(existing) = self.order_repo.find_by_idempotency_key(idempotency_key).await? {
            return Ok(existing);
        }

        // Create new order
        let mut order = Order::new(idempotency_key, items);
        order.validate().map_err(|e| anyhow::anyhow!("Order validation failed: {}", e))?;

        // Create domain event
        let event = OrderCreatedEvent::new(
            order.id,
            order.idempotency_key,
            order.state,
            order.items.len(),
        );

        // Save order and event in a single transaction
        let pool = self.order_repo.pool();
        let mut tx = pool.begin().await?;

        // Save order within transaction
        self.order_repo.create_in_tx(&mut tx, &order).await?;

        // Save event to outbox within same transaction
        let outbox_event = OutboxEvent {
            id: Uuid::new_v4(),
            event_type: event.event_type().to_string(),
            payload: serde_json::to_value(&event)?,
            order_id: event.order_id(),
            created_at: event.occurred_at(),
            dispatched_at: None,
        };
        self.outbox_repo.save(&mut tx, &outbox_event).await?;

        // Commit transaction
        tx.commit().await?;

        Ok(order)
    }

    /// Retrieves an order by ID
    pub async fn get_order(&self, order_id: Uuid) -> Result<Option<Order>> {
        self.order_repo.find_by_id(order_id).await
    }

    /// Updates the order state
    /// 
    /// Validates the state transition and emits appropriate domain events.
    /// Uses a transaction to ensure atomicity: order update and outbox event are saved together.
    pub async fn update_order_state(
        &self,
        order_id: Uuid,
        new_state: OrderState,
    ) -> Result<Order> {
        let mut order = self
            .order_repo
            .find_by_id(order_id)
            .await?
            .ok_or_else(|| anyhow::anyhow!("Order not found"))?;

        // Attempt state transition
        order.transition_to(new_state)?;

        // Emit appropriate domain event
        let (event_type, event_payload) = match order.state {
            OrderState::Confirmed => {
                let event = OrderConfirmedEvent::new(order.id);
                (event.event_type().to_string(), serde_json::to_value(&event)?)
            }
            OrderState::Shipped => {
                let event = OrderShippedEvent::new(order.id);
                (event.event_type().to_string(), serde_json::to_value(&event)?)
            }
            OrderState::Cancelled => {
                let event = OrderCancelledEvent::new(order.id);
                (event.event_type().to_string(), serde_json::to_value(&event)?)
            }
            OrderState::Created => {
                // No event for created state (already emitted during creation)
                // Just update the order
                self.order_repo.update(&order).await?;
                return Ok(order);
            }
        };

        // Save order update and event in a single transaction
        let pool = self.order_repo.pool();
        let mut tx = pool.begin().await?;

        // Update order within transaction
        // Note: We need to add an update_in_tx method, but for now we'll do it directly
        let rows_affected = sqlx::query!(
            r#"
            UPDATE orders
            SET state = $1, version = $2, updated_at = $3
            WHERE id = $4 AND version = $5
            "#,
            order.state,
            order.version,
            order.updated_at,
            order.id,
            order.version - 1
        )
        .execute(&mut *tx)
        .await?;

        if rows_affected.rows_affected() == 0 {
            return Err(anyhow::anyhow!(
                "Order update failed: version mismatch or order not found"
            ));
        }

        // Save event to outbox within same transaction
        let outbox_event = OutboxEvent {
            id: Uuid::new_v4(),
            event_type: event_type.clone(),
            payload: event_payload,
            order_id: order.id,
            created_at: chrono::Utc::now(),
            dispatched_at: None,
        };
        self.outbox_repo.save(&mut tx, &outbox_event).await?;

        // Commit transaction
        tx.commit().await?;

        Ok(order)
    }
}

// Note: The above implementation has a limitation - we can't easily do cross-repository
// transactions without access to the pool. In production, we'd use a Unit of Work pattern
// or pass the transaction context. For now, let's refactor to accept a pool.

// Let me refactor this to properly handle transactions:
