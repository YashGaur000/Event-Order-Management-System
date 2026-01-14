use crate::domain::OrderState;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Base trait for all domain events
/// 
/// Domain events represent something important that happened in the domain.
/// They are immutable facts that occurred at a specific point in time.
pub trait DomainEvent: Send + Sync {
    fn event_type(&self) -> &'static str;
    fn occurred_at(&self) -> DateTime<Utc>;
    fn order_id(&self) -> Uuid;
}

/// Event emitted when an order is created
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderCreatedEvent {
    pub order_id: Uuid,
    pub idempotency_key: Uuid,
    pub state: OrderState,
    pub items_count: usize,
    pub occurred_at: DateTime<Utc>,
}

impl DomainEvent for OrderCreatedEvent {
    fn event_type(&self) -> &'static str {
        "order.created"
    }

    fn occurred_at(&self) -> DateTime<Utc> {
        self.occurred_at
    }

    fn order_id(&self) -> Uuid {
        self.order_id
    }
}

impl OrderCreatedEvent {
    pub fn new(order_id: Uuid, idempotency_key: Uuid, state: OrderState, items_count: usize) -> Self {
        Self {
            order_id,
            idempotency_key,
            state,
            items_count,
            occurred_at: Utc::now(),
        }
    }
}

/// Event emitted when an order is confirmed
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderConfirmedEvent {
    pub order_id: Uuid,
    pub occurred_at: DateTime<Utc>,
}

impl DomainEvent for OrderConfirmedEvent {
    fn event_type(&self) -> &'static str {
        "order.confirmed"
    }

    fn occurred_at(&self) -> DateTime<Utc> {
        self.occurred_at
    }

    fn order_id(&self) -> Uuid {
        self.order_id
    }
}

impl OrderConfirmedEvent {
    pub fn new(order_id: Uuid) -> Self {
        Self {
            order_id,
            occurred_at: Utc::now(),
        }
    }
}

/// Event emitted when an order is shipped
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderShippedEvent {
    pub order_id: Uuid,
    pub occurred_at: DateTime<Utc>,
}

impl DomainEvent for OrderShippedEvent {
    fn event_type(&self) -> &'static str {
        "order.shipped"
    }

    fn occurred_at(&self) -> DateTime<Utc> {
        self.occurred_at
    }

    fn order_id(&self) -> Uuid {
        self.order_id
    }
}

impl OrderShippedEvent {
    pub fn new(order_id: Uuid) -> Self {
        Self {
            order_id,
            occurred_at: Utc::now(),
        }
    }
}

/// Event emitted when an order is cancelled
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderCancelledEvent {
    pub order_id: Uuid,
    pub occurred_at: DateTime<Utc>,
}

impl DomainEvent for OrderCancelledEvent {
    fn event_type(&self) -> &'static str {
        "order.cancelled"
    }

    fn occurred_at(&self) -> DateTime<Utc> {
        self.occurred_at
    }

    fn order_id(&self) -> Uuid {
        self.order_id
    }
}

impl OrderCancelledEvent {
    pub fn new(order_id: Uuid) -> Self {
        Self {
            order_id,
            occurred_at: Utc::now(),
        }
    }
}


