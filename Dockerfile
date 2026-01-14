# Build stage
FROM rust:1.75 as builder

WORKDIR /app

# Copy manifest files
COPY Cargo.toml Cargo.lock ./

# Copy source code
COPY src ./src
COPY migrations ./migrations

# Build the application
RUN cargo build --release

# Runtime stage
FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy the binary from builder
COPY --from=builder /app/target/release/eventoms_backend /app/eventoms_backend

# Copy migrations
COPY --from=builder /app/migrations ./migrations

# Expose port (can be overridden via OMS_API_PORT env var)
EXPOSE 8080

# Run the application
# All configuration is loaded from environment variables
# See docker-compose.yml and .env file for configuration
CMD ["./eventoms_backend"]


