use crate::api::routes::AppState;
use crate::domain::{CreateOrderRequest, UpdateOrderStatusRequest};
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
};
use serde_json::{json, Value};
use uuid::Uuid;
use validator::Validate;

/// Creates a new order
pub async fn create_order(
    State(state): State<AppState>,
    Json(request): Json<CreateOrderRequest>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    // Validate request
    if let Err(errors) = request.validate() {
        let error_details: serde_json::Value = serde_json::to_value(&errors).unwrap_or_else(|_| json!({}));
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "Validation failed", "details": error_details })),
        ));
    }

    // Validate items
    for item in &request.items {
        if let Err(errors) = item.validate() {
            let error_details: serde_json::Value = serde_json::to_value(&errors).unwrap_or_else(|_| json!({}));
            return Err((
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": "Invalid order item", "details": error_details })),
            ));
        }
    }

    match state
        .order_service
        .create_order(request.idempotency_key, request.items)
        .await
    {
        Ok(order) => Ok(Json(json!({
            "id": order.id,
            "idempotency_key": order.idempotency_key,
            "state": order.state,
            "items": order.items,
            "version": order.version,
            "created_at": order.created_at,
            "updated_at": order.updated_at,
        }))),
        Err(e) => {
            tracing::error!("Failed to create order: {}", e);
            Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": "Failed to create order", "message": e.to_string() })),
            ))
        }
    }
}

/// Retrieves an order by ID
pub async fn get_order(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    match state.order_service.get_order(order_id).await {
        Ok(Some(order)) => Ok(Json(json!({
            "id": order.id,
            "idempotency_key": order.idempotency_key,
            "state": order.state,
            "items": order.items,
            "version": order.version,
            "created_at": order.created_at,
            "updated_at": order.updated_at,
        }))),
        Ok(None) => Err((
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "Order not found" })),
        )),
        Err(e) => {
            tracing::error!("Failed to get order: {}", e);
            Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": "Failed to get order", "message": e.to_string() })),
            ))
        }
    }
}

/// Updates the status of an order
pub async fn update_order_status(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    Json(request): Json<UpdateOrderStatusRequest>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    match state
        .order_service
        .update_order_state(order_id, request.state)
        .await
    {
        Ok(order) => Ok(Json(json!({
            "id": order.id,
            "idempotency_key": order.idempotency_key,
            "state": order.state,
            "items": order.items,
            "version": order.version,
            "created_at": order.created_at,
            "updated_at": order.updated_at,
        }))),
        Err(e) => {
            // Check if it's a state transition error
            if e.to_string().contains("Invalid state transition")
                || e.to_string().contains("already in state")
            {
                return Err((
                    StatusCode::BAD_REQUEST,
                    Json(json!({ "error": "Invalid state transition", "message": e.to_string() })),
                ));
            }

            if e.to_string().contains("not found") {
                return Err((
                    StatusCode::NOT_FOUND,
                    Json(json!({ "error": "Order not found" })),
                ));
            }

            tracing::error!("Failed to update order status: {}", e);
            Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": "Failed to update order status", "message": e.to_string() })),
            ))
        }
    }
}

