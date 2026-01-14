use axum::{
    extract::Request,
    http::StatusCode,
    middleware::Next,
    response::Response,
};
use tracing::{info, warn};

/// Logging middleware for request/response logging
pub async fn logging(request: Request, next: Next) -> Response {
    let method = request.method().clone();
    let uri = request.uri().clone();
    let start = std::time::Instant::now();

    info!("{} {}", method, uri);

    let response = next.run(request).await;

    let duration = start.elapsed();
    let status = response.status();

    if status.is_server_error() {
        warn!("{} {} -> {} ({}ms)", method, uri, status, duration.as_millis());
    } else {
        info!("{} {} -> {} ({}ms)", method, uri, status, duration.as_millis());
    }

    response
}

/// Authentication middleware
/// 
/// In production, this would validate JWT tokens.
/// For now, it's a placeholder that accepts all requests.
pub async fn auth(request: Request, next: Next) -> Result<Response, StatusCode> {
    // Extract Authorization header
    let auth_header = request
        .headers()
        .get("Authorization")
        .and_then(|h| h.to_str().ok());

    // In production, validate JWT token here
    // For now, we'll just check if the header exists
    if auth_header.is_none() {
        // In production, return 401 Unauthorized
        // For development, we'll allow requests without auth
        // return Err(StatusCode::UNAUTHORIZED);
    }

    Ok(next.run(request).await)
}


