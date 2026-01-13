use crate::domain::{OrderItem, OrderState, OrderStateTransitionError};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

/// Core domain entity representing an order
/// 
/// This is the aggregate root for the order domain.
/// All business rules and state transitions are enforced here.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Order {
    pub id: Uuid,
    pub idempotency_key: Uuid,
    pub state: OrderState,
    pub items: Vec<OrderItem>,
    pub version: i64, // Optimistic locking version
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Order {
    /// Creates a new order in the CREATED state
    pub fn new(idempotency_key: Uuid, items: Vec<OrderItem>) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            idempotency_key,
            state: OrderState::Created,
            items,
            version: 1,
            created_at: now,
            updated_at: now,
        }
    }

    /// Transitions the order to a new state
    /// 
    /// Returns the new state if transition is valid, otherwise an error.
    /// This method enforces business rules and maintains consistency.
    pub fn transition_to(&mut self, new_state: OrderState) -> Result<(), OrderStateTransitionError> {
        let new_state = self.state.transition_to(new_state)?;
        self.state = new_state;
        self.updated_at = Utc::now();
        self.version += 1;
        Ok(())
    }

    /// Checks if the order can be modified
    pub fn can_be_modified(&self) -> bool {
        !self.state.is_terminal()
    }

    /// Validates the order's business invariants
    pub fn validate(&self) -> Result<(), String> {
        if self.items.is_empty() {
            return Err("Order must have at least one item".to_string());
        }

        for item in &self.items {
            if item.quantity == 0 {
                return Err("Order items must have quantity > 0".to_string());
            }
        }

        Ok(())
    }
}

/// Request DTO for creating an order
#[derive(Debug, Deserialize, Validate)]
pub struct CreateOrderRequest {
    pub idempotency_key: Uuid,
    
    #[validate(length(min = 1))]
    pub items: Vec<OrderItem>,
}

/// Request DTO for updating order status
#[derive(Debug, Deserialize)]
pub struct UpdateOrderStatusRequest {
    pub state: OrderState,
}

