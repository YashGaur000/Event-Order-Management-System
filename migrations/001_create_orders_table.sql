-- Create order_state enum type
CREATE TYPE order_state AS ENUM ('CREATED', 'CONFIRMED', 'SHIPPED', 'CANCELLED');

-- Create orders table
CREATE TABLE orders (
    id UUID PRIMARY KEY,
    idempotency_key UUID NOT NULL UNIQUE,
    state order_state NOT NULL DEFAULT 'CREATED',
    version BIGINT NOT NULL DEFAULT 1,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Create index on idempotency_key for fast lookups
CREATE INDEX idx_orders_idempotency_key ON orders(idempotency_key);

-- Create index on state for filtering
CREATE INDEX idx_orders_state ON orders(state);

-- Create order_items table
CREATE TABLE order_items (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    order_id UUID NOT NULL REFERENCES orders(id) ON DELETE CASCADE,
    product_id VARCHAR(255) NOT NULL,
    quantity INTEGER NOT NULL CHECK (quantity > 0),
    unit_price DECIMAL(10, 2),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Create index on order_id for fast lookups
CREATE INDEX idx_order_items_order_id ON order_items(order_id);

-- Create outbox_events table for transactional outbox pattern
CREATE TABLE outbox_events (
    id UUID PRIMARY KEY,
    event_type VARCHAR(255) NOT NULL,
    payload JSONB NOT NULL,
    order_id UUID NOT NULL REFERENCES orders(id) ON DELETE CASCADE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    dispatched_at TIMESTAMPTZ
);

-- Create index on dispatched_at for efficient querying of pending events
CREATE INDEX idx_outbox_events_dispatched_at ON outbox_events(dispatched_at) WHERE dispatched_at IS NULL;

-- Create index on order_id for filtering
CREATE INDEX idx_outbox_events_order_id ON outbox_events(order_id);


