use serde::{Deserialize, Serialize};
use std::fmt;
use thiserror::Error;

/// Represents the valid states of an order in the state machine
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "order_state", rename_all = "UPPERCASE")]
pub enum OrderState {
    Created,
    Confirmed,
    Shipped,
    Cancelled,
}

impl fmt::Display for OrderState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OrderState::Created => write!(f, "CREATED"),
            OrderState::Confirmed => write!(f, "CONFIRMED"),
            OrderState::Shipped => write!(f, "SHIPPED"),
            OrderState::Cancelled => write!(f, "CANCELLED"),
        }
    }
}

#[derive(Debug, Error)]
pub enum OrderStateTransitionError {
    #[error("Invalid state transition: cannot transition from {from} to {to}")]
    InvalidTransition { from: OrderState, to: OrderState },
    #[error("Order is already in state {state}")]
    AlreadyInState { state: OrderState },
}

impl OrderState {
    /// Validates if a transition from the current state to the target state is allowed
    pub fn can_transition_to(&self, target: OrderState) -> bool {
        match (self, target) {
            // Created can go to Confirmed, Shipped, or Cancelled
            (OrderState::Created, OrderState::Confirmed)
            | (OrderState::Created, OrderState::Shipped)
            | (OrderState::Created, OrderState::Cancelled) => true,
            
            // Confirmed can go to Shipped or Cancelled
            (OrderState::Confirmed, OrderState::Shipped)
            | (OrderState::Confirmed, OrderState::Cancelled) => true,
            
            // Terminal states cannot transition
            (OrderState::Shipped, _) | (OrderState::Cancelled, _) => false,
            
            // Same state is not a valid transition
            (from, to) if *from == to => false,
            
            // All other transitions are invalid
            _ => false,
        }
    }

    /// Attempts to transition to a new state, returning an error if invalid
    pub fn transition_to(&self, target: OrderState) -> Result<OrderState, OrderStateTransitionError> {
        if *self == target {
            return Err(OrderStateTransitionError::AlreadyInState { state: target });
        }

        if !self.can_transition_to(target) {
            return Err(OrderStateTransitionError::InvalidTransition {
                from: *self,
                to: target,
            });
        }

        Ok(target)
    }

    /// Checks if the order is in a terminal state (cannot be modified further)
    pub fn is_terminal(&self) -> bool {
        matches!(self, OrderState::Shipped | OrderState::Cancelled)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_transitions() {
        assert!(OrderState::Created.can_transition_to(OrderState::Confirmed));
        assert!(OrderState::Created.can_transition_to(OrderState::Shipped));
        assert!(OrderState::Created.can_transition_to(OrderState::Cancelled));
        assert!(OrderState::Confirmed.can_transition_to(OrderState::Shipped));
        assert!(OrderState::Confirmed.can_transition_to(OrderState::Cancelled));
    }

    #[test]
    fn test_invalid_transitions() {
        assert!(!OrderState::Shipped.can_transition_to(OrderState::Confirmed));
        assert!(!OrderState::Cancelled.can_transition_to(OrderState::Shipped));
        assert!(!OrderState::Confirmed.can_transition_to(OrderState::Created));
    }

    #[test]
    fn test_terminal_states() {
        assert!(OrderState::Shipped.is_terminal());
        assert!(OrderState::Cancelled.is_terminal());
        assert!(!OrderState::Created.is_terminal());
        assert!(!OrderState::Confirmed.is_terminal());
    }
}


