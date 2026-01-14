# Event-Driven Order Management System (OMS)

A production-ready, event-driven Order Management System built with Rust, designed for reliability, consistency, and scalability.

## Architecture

This system implements a **Modular Monolith** architecture with event-driven internals:

- **API Layer**: Stateless HTTP API using Axum
- **Domain Layer**: Core business logic with state machine
- **Persistence Layer**: PostgreSQL with ACID transactions
- **Transactional Outbox**: Reliable event publishing pattern
- **Background Workers**: Event processing and publishing

## Features

### Core Functionality

- ✅ **Order Creation** with idempotency support
- ✅ **State Machine** with validated transitions (CREATED → CONFIRMED → SHIPPED / CANCELLED)
- ✅ **Transactional Outbox** for reliable event publishing
- ✅ **Optimistic Locking** to prevent concurrent modification conflicts
- ✅ **Domain Events** for order lifecycle tracking

### Non-Functional Requirements

- ✅ **Idempotent APIs** - Duplicate requests return existing orders
- ✅ **ACID Transactions** - Order and events saved atomically
- ✅ **Structured Logging** - JSON-formatted logs with tracing
- ✅ **Request Tracing** - End-to-end request tracking
- ✅ **Graceful Shutdown** - Clean resource cleanup

## Technology Stack

| Layer | Technology |
|-------|-----------|
| Language | Rust 1.75+ |
| Web Framework | Axum 0.7 |
| Runtime | Tokio |
| Database | PostgreSQL 16 |
| Messaging | Kafka/Redpanda (abstracted) |
| Observability | Tracing (OpenTelemetry-ready) |

## Project Structure

```
src/
├── api/           # HTTP handlers, routes, middleware
├── config/        # Configuration management
├── domain/        # Business logic, entities, events
├── events/        # Event publisher abstraction
├── repository/    # Data access layer
├── service/       # Application services
├── workers/       # Background workers
└── main.rs        # Application entry point
```

## Getting Started

### Prerequisites

- Rust 1.75 or later
- Docker and Docker Compose
- PostgreSQL 16 (or use Docker)

### Quick Start with Docker

1. **Clone and navigate to the project:**
   ```bash
   cd eventoms_backend
   ```

2. **Start dependencies (PostgreSQL and Kafka):**
   ```bash
   docker-compose up -d postgres kafka
   ```

3. **Run database migrations:**
   ```bash
   # Install sqlx-cli if not already installed
   cargo install sqlx-cli --features postgres

   # Run migrations
   sqlx migrate run --database-url postgresql://postgres:Postgres1.@localhost:5433/eventoms
   ```

4. **Set up environment variables:**
   ```bash
   cp .env.example .env
   # Edit .env with your configuration
   ```

5. **Run the application:**
   ```bash
   cargo run
   ```

   Or with Docker:
   ```bash
   docker-compose up app
   ```

### Manual Setup

1. **Create PostgreSQL database:**
   ```sql
   CREATE DATABASE eventoms;
   ```

2. **Run migrations:**
   ```bash
   sqlx migrate run
   ```

3. **Start Kafka/Redpanda** (or use Docker Compose)

4. **Run the application:**
   ```bash
   cargo run
   ```

## API Endpoints

### Create Order

```http
POST /orders
Content-Type: application/json

{
  "idempotency_key": "550e8400-e29b-41d4-a716-446655440000",
  "items": [
    {
      "product_id": "prod-123",
      "quantity": 2,
      "unit_price": 29.99
    }
  ]
}
```

**Response:**
```json
{
  "id": "123e4567-e89b-12d3-a456-426614174000",
  "idempotency_key": "550e8400-e29b-41d4-a716-446655440000",
  "state": "CREATED",
  "items": [...],
  "version": 1,
  "created_at": "2024-01-01T00:00:00Z",
  "updated_at": "2024-01-01T00:00:00Z"
}
```

### Get Order

```http
GET /orders/{order_id}
```

### Update Order Status

```http
PATCH /orders/{order_id}/status
Content-Type: application/json

{
  "state": "CONFIRMED"
}
```

**Valid State Transitions:**
- `CREATED` → `CONFIRMED`, `SHIPPED`, `CANCELLED`
- `CONFIRMED` → `SHIPPED`, `CANCELLED`
- `SHIPPED` → (terminal)
- `CANCELLED` → (terminal)

## Configuration

Configuration is loaded from environment variables with the `OMS_` prefix:

| Variable | Description | Default |
|----------|-------------|---------|
| `OMS_API_HOST` | API server host | `0.0.0.0` |
| `OMS_API_PORT` | API server port | `8080` |
| `OMS_DATABASE_URL` | PostgreSQL connection string | `postgresql://postgres:Postgres1.@localhost:5433/eventoms` |
| `OMS_EVENTS_BROKER_URL` | Kafka broker URL | `localhost:9092` |
| `OMS_WORKERS_OUTBOX_POLL_INTERVAL_SECS` | Outbox polling interval (seconds) | `5` |

## Architecture Patterns

### Transactional Outbox

The system uses the **Transactional Outbox Pattern** to ensure reliable event publishing:

1. Order and domain event are saved in the same database transaction
2. Background worker polls the outbox table for pending events
3. Events are published to Kafka and marked as dispatched
4. If publishing fails, events remain in outbox for retry

This guarantees **at-least-once delivery** and prevents lost events.

### State Machine

Order state transitions are enforced at the domain level:

- Invalid transitions are rejected with clear error messages
- State changes are atomic (transactional)
- Terminal states prevent further modifications

### Optimistic Locking

Orders use a `version` column for optimistic locking:

- Prevents lost updates in concurrent scenarios
- Update operations check version before applying changes
- Version mismatch returns an error

## Development

### Running Tests

```bash
cargo test
```

### Database Migrations

Create a new migration:
```bash
sqlx migrate add <migration_name>
```

Run migrations:
```bash
sqlx migrate run
```

### Logging

The application uses structured JSON logging. Set log level:

```bash
RUST_LOG=debug cargo run
```

## Production Considerations

### Security

- [ ] Replace default JWT secret with strong, randomly generated secret
- [ ] Enable HTTPS/TLS
- [ ] Implement proper authentication (JWT validation in middleware)
- [ ] Use connection string encryption
- [ ] Implement rate limiting

### Performance

- [ ] Add connection pooling configuration
- [ ] Implement caching layer (Redis) for read-heavy operations
- [ ] Add database query optimization
- [ ] Implement batch event publishing
- [ ] Add metrics collection (Prometheus)

### Observability

- [ ] Integrate with OpenTelemetry
- [ ] Add distributed tracing
- [ ] Set up metrics dashboard
- [ ] Configure alerting

### Scalability

- [ ] Horizontal scaling with load balancer
- [ ] Database read replicas
- [ ] Partition Kafka topics by order ID
- [ ] Implement circuit breakers

## License

This project is provided as-is for educational and demonstration purposes.


