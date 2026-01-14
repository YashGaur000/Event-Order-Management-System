use serde::{Deserialize, Serialize};
use validator::Validate;

/// Represents an item within an order
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct OrderItem {
    #[validate(length(min = 1))]
    pub product_id: String,
    
    #[validate(range(min = 1))]
    pub quantity: u32,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit_price: Option<f64>,
}

impl OrderItem {
    pub fn new(product_id: String, quantity: u32) -> Self {
        Self {
            product_id,
            quantity,
            unit_price: None,
        }
    }

    pub fn with_price(mut self, price: f64) -> Self {
        self.unit_price = Some(price);
        self
    }
}


