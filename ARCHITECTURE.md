# Architecture Documentation

## System Overview

The Event-Driven Order Management System (OMS) is built as a **Modular Monolith** with clear separation of concerns, designed to evolve into microservices if needed.

## Architecture Layers

### 1. API Layer (`src/api/`)

**Responsibility**: HTTP request handling, validation, authentication, and response formatting.

**Components**:
- **Routes** (`routes.rs`): Defines HTTP endpoints and middleware stack
- **Handlers** (`handlers.rs`): Request processing logic
- **Middleware** (`middleware.rs`): Cross-cutting concerns (logging, auth)

**Key Characteristics**:
- Stateless (no session state)
- JSON-based APIs
- Request/response logging
- Error handling and status codes

### 2. Domain Layer (`src/domain/`)

**Responsibility**: Core business logic, entities, and domain events.

**Components**:
- **Order** (`order.rs`): Aggregate root with business rules
- **OrderState** (`order_state.rs`): State machine with validated transitions
- **OrderItem** (`order_item.rs`): Value object for order items
- **Events** (`events.rs`): Domain events (OrderCreated, OrderConfirmed, etc.)

**Key Principles**:
- **Rich Domain Model**: Business logic in entities, not services
- **State Machine**: Enforced transitions prevent invalid states
- **Domain Events**: Immutable facts about domain occurrences
- **Invariants**: Validation at domain level

### 3. Service Layer (`src/service/`)

**Responsibility**: Orchestrates domain logic, persistence, and event publishing.

**Components**:
- **OrderService**: Application service coordinating repositories and event publishing

**Key Responsibilities**:
- Transaction management (ensures atomicity)
- Idempotency handling
- Event creation and outbox persistence
- Business workflow orchestration

### 4. Repository Layer (`src/repository/`)

**Responsibility**: Data access abstraction.

**Components**:
- **OrderRepository**: Order persistence operations
- **OutboxRepository**: Transactional outbox operations

**Key Principles**:
- **Repository Pattern**: Abstracts data access
- **Trait-based**: Allows swapping implementations
- **Transaction Support**: Methods for transactional operations

### 5. Events Layer (`src/events/`)

**Responsibility**: Event publishing abstraction.

**Components**:
- **EventPublisher**: Trait for message broker integration
- **KafkaEventPublisher**: Kafka implementation (placeholder)

**Design**:
- Abstraction allows swapping message brokers
- Currently logs events (production would use rdkafka)

### 6. Workers Layer (`src/workers/`)

**Responsibility**: Background processing.

**Components**:
- **OutboxWorker**: Polls outbox and publishes events

**Key Features**:
- Polls outbox table for pending events
- Publishes to message broker
- Marks events as dispatched
- Retries on failure

## Design Patterns

### 1. Transactional Outbox Pattern

**Problem**: Ensuring reliable event publishing when database and message broker are separate systems.

**Solution**:
1. Save order and domain event in same database transaction
2. Event stored in `outbox_events` table
3. Background worker polls outbox
4. Worker publishes to broker and marks as dispatched

**Benefits**:
- **Atomicity**: Order and event saved together
- **Reliability**: Events never lost (retry on failure)
- **Consistency**: At-least-once delivery guarantee

### 2. State Machine Pattern

**Implementation**: `OrderState` enum with transition validation.

**Valid Transitions**:
```
CREATED → CONFIRMED
CREATED → SHIPPED
CREATED → CANCELLED
CONFIRMED → SHIPPED
CONFIRMED → CANCELLED
```

**Terminal States**: `SHIPPED`, `CANCELLED` (cannot transition further)

**Benefits**:
- Prevents invalid state transitions
- Clear business rules
- Type-safe state management

### 3. Optimistic Locking

**Implementation**: `version` column on orders table.

**How it works**:
- Each order has a version number
- Updates check version matches expected value
- Concurrent updates fail if version mismatch

**Benefits**:
- Prevents lost updates
- No database-level locking needed
- Good performance for low-contention scenarios

### 4. Repository Pattern

**Implementation**: Trait-based repositories with PostgreSQL implementations.

**Benefits**:
- Decouples domain from persistence
- Enables testing with in-memory implementations
- Allows swapping data stores

### 5. Domain Events

**Implementation**: Immutable event structs implementing `DomainEvent` trait.

**Event Types**:
- `OrderCreatedEvent`: Order created
- `OrderConfirmedEvent`: Order confirmed
- `OrderShippedEvent`: Order shipped
- `OrderCancelledEvent`: Order cancelled

**Benefits**:
- Audit trail
- Event sourcing capability
- Integration with other services

## Data Flow

### Order Creation Flow

```
1. HTTP Request → API Handler
2. Handler → OrderService.create_order()
3. Service checks idempotency (returns existing if found)
4. Service creates Order entity
5. Service validates order
6. Service starts database transaction
7. Service saves order (OrderRepository)
8. Service saves event to outbox (OutboxRepository)
9. Service commits transaction
10. Response returned to client
11. Background worker picks up event from outbox
12. Worker publishes to Kafka
13. Worker marks event as dispatched
```

### Order State Update Flow

```
1. HTTP Request → API Handler
2. Handler → OrderService.update_order_state()
3. Service loads order
4. Service validates state transition
5. Service updates order state
6. Service starts database transaction
7. Service updates order (OrderRepository)
8. Service creates domain event
9. Service saves event to outbox
10. Service commits transaction
11. Response returned to client
12. Background worker processes event (same as creation)
```

## Database Schema

### Tables

**orders**:
- `id` (UUID, PK)
- `idempotency_key` (UUID, UNIQUE)
- `state` (order_state enum)
- `version` (BIGINT, for optimistic locking)
- `created_at`, `updated_at` (TIMESTAMPTZ)

**order_items**:
- `id` (UUID, PK)
- `order_id` (UUID, FK → orders)
- `product_id` (VARCHAR)
- `quantity` (INTEGER)
- `unit_price` (DECIMAL)

**outbox_events**:
- `id` (UUID, PK)
- `event_type` (VARCHAR)
- `payload` (JSONB)
- `order_id` (UUID, FK → orders)
- `created_at` (TIMESTAMPTZ)
- `dispatched_at` (TIMESTAMPTZ, NULL for pending)

### Indexes

- `idx_orders_idempotency_key`: Fast idempotency lookups
- `idx_orders_state`: Filter by state
- `idx_order_items_order_id`: Join optimization
- `idx_outbox_events_dispatched_at`: Efficient pending event queries

## Error Handling

### Domain Errors

- **OrderStateTransitionError**: Invalid state transition
- **Validation Errors**: Business rule violations

### Infrastructure Errors

- **Database Errors**: Connection failures, constraint violations
- **Event Publishing Errors**: Broker unavailable (handled by outbox retry)

### Error Propagation

- Domain errors → Service layer → API layer → HTTP status codes
- Infrastructure errors → Logged and returned as 500 (or appropriate status)

## Concurrency & Consistency

### Idempotency

- **Key**: `idempotency_key` in request
- **Behavior**: Duplicate keys return existing order
- **Storage**: Unique constraint on `idempotency_key`

### Optimistic Locking

- **Mechanism**: Version column
- **Conflict Resolution**: Return error, client retries
- **Use Case**: Concurrent order updates

### Transaction Boundaries

- **Order Creation**: Order + outbox event in single transaction
- **Order Update**: Order update + outbox event in single transaction
- **Event Publishing**: Separate transaction (background worker)

## Scalability Considerations

### Current Design (Monolith)

- Single process handles all requests
- Shared database connection pool
- Single outbox worker

### Evolution Path (Microservices)

1. **Split by Domain**:
   - Order Service (current)
   - Payment Service
   - Shipping Service

2. **Event-Driven Communication**:
   - Services communicate via events
   - Event bus (Kafka) as integration layer

3. **Database per Service**:
   - Each service owns its data
   - No shared database

4. **API Gateway**:
   - Single entry point
   - Routes to appropriate service

## Security Considerations

### Current State

- JWT authentication middleware (placeholder)
- Input validation
- SQL injection prevention (parameterized queries)

### Production Requirements

- [ ] Strong JWT secret
- [ ] HTTPS/TLS
- [ ] Rate limiting
- [ ] API key management
- [ ] Role-based access control
- [ ] Audit logging

## Observability

### Logging

- **Format**: Structured JSON
- **Levels**: Error, Warn, Info, Debug
- **Context**: Request IDs, user IDs, order IDs

### Metrics (Future)

- Request rate
- Error rate
- Latency (p50, p95, p99)
- Database connection pool usage
- Outbox processing rate

### Tracing (Future)

- Distributed tracing (OpenTelemetry)
- Request flow across services
- Database query timing

## Testing Strategy

### Unit Tests

- Domain logic (state machine, validation)
- Repository implementations (with test database)
- Service layer (with mocked repositories)

### Integration Tests

- API endpoints (end-to-end)
- Database transactions
- Event publishing

### Load Tests

- Concurrent order creation
- State transition conflicts
- Outbox processing under load

## Deployment

### Containerization

- Docker image with multi-stage build
- Minimal runtime image (Debian slim)
- Migrations included in image

### Orchestration

- Docker Compose for local development
- Kubernetes-ready (can be adapted)

### Database Migrations

- SQLx migrations
- Run on application startup
- Versioned and reversible

## Future Enhancements

1. **Caching**: Redis for read-heavy operations
2. **Read Replicas**: Database read scaling
3. **Event Sourcing**: Full event history
4. **CQRS**: Separate read/write models
5. **Saga Pattern**: Distributed transactions
6. **Circuit Breakers**: Resilience patterns
7. **Metrics**: Prometheus integration
8. **Tracing**: OpenTelemetry integration

