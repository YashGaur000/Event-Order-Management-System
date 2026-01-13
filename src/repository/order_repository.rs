use crate::domain::Order;
use async_trait::async_trait;
use sqlx::PgPool;
use uuid::Uuid;

/// Repository trait for order persistence
/// 
/// This abstraction allows us to swap implementations (e.g., for testing)
/// and keeps the domain layer decoupled from persistence details.
#[async_trait]
pub trait OrderRepository: Send + Sync {
    async fn create(&self, order: &Order) -> anyhow::Result<()>;
    async fn create_in_tx(
        &self,
        tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
        order: &Order,
    ) -> anyhow::Result<()>;
    async fn find_by_id(&self, id: Uuid) -> anyhow::Result<Option<Order>>;
    async fn find_by_idempotency_key(&self, key: Uuid) -> anyhow::Result<Option<Order>>;
    async fn update(&self, order: &Order) -> anyhow::Result<()>;
    fn pool(&self) -> &PgPool;
}

/// PostgreSQL implementation of OrderRepository
pub struct PostgresOrderRepository {
    pool: PgPool,
}

impl PostgresOrderRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl OrderRepository for PostgresOrderRepository {
    async fn create(&self, order: &Order) -> anyhow::Result<()> {
        let mut tx = self.pool.begin().await?;
        self.create_in_tx(&mut tx, order).await?;
        tx.commit().await?;
        Ok(())
    }

    async fn create_in_tx(
        &self,
        tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
        order: &Order,
    ) -> anyhow::Result<()> {
        // Insert order
        sqlx::query!(
            r#"
            INSERT INTO orders (id, idempotency_key, state, version, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6)
            "#,
            order.id,
            order.idempotency_key,
            order.state,
            order.version,
            order.created_at,
            order.updated_at
        )
        .execute(&mut **tx)
        .await?;

        // Insert order items
        for item in &order.items {
            sqlx::query!(
                r#"
                INSERT INTO order_items (order_id, product_id, quantity, unit_price)
                VALUES ($1, $2, $3, $4)
                "#,
                order.id,
                item.product_id,
                item.quantity as i32,
                item.unit_price
            )
            .execute(&mut **tx)
            .await?;
        }

        Ok(())
    }

    async fn find_by_id(&self, id: Uuid) -> anyhow::Result<Option<Order>> {
        let order_row = sqlx::query!(
            r#"
            SELECT id, idempotency_key, state, version, created_at, updated_at
            FROM orders
            WHERE id = $1
            "#,
            id
        )
        .fetch_optional(&self.pool)
        .await?;

        let Some(order_row) = order_row else {
            return Ok(None);
        };

        let items = sqlx::query_as!(
            OrderItemRow,
            r#"
            SELECT product_id, quantity, unit_price
            FROM order_items
            WHERE order_id = $1
            ORDER BY product_id
            "#,
            id
        )
        .fetch_all(&self.pool)
        .await?;

        let items = items
            .into_iter()
            .map(|row| crate::domain::OrderItem {
                product_id: row.product_id,
                quantity: row.quantity as u32,
                unit_price: row.unit_price,
            })
            .collect();

        Ok(Some(Order {
            id: order_row.id,
            idempotency_key: order_row.idempotency_key,
            state: order_row.state,
            items,
            version: order_row.version,
            created_at: order_row.created_at,
            updated_at: order_row.updated_at,
        }))
    }

    async fn find_by_idempotency_key(&self, key: Uuid) -> anyhow::Result<Option<Order>> {
        let order_row = sqlx::query!(
            r#"
            SELECT id, idempotency_key, state, version, created_at, updated_at
            FROM orders
            WHERE idempotency_key = $1
            "#,
            key
        )
        .fetch_optional(&self.pool)
        .await?;

        let Some(order_row) = order_row else {
            return Ok(None);
        };

        let items = sqlx::query_as!(
            OrderItemRow,
            r#"
            SELECT product_id, quantity, unit_price
            FROM order_items
            WHERE order_id = $1
            ORDER BY product_id
            "#,
            order_row.id
        )
        .fetch_all(&self.pool)
        .await?;

        let items = items
            .into_iter()
            .map(|row| crate::domain::OrderItem {
                product_id: row.product_id,
                quantity: row.quantity as u32,
                unit_price: row.unit_price,
            })
            .collect();

        Ok(Some(Order {
            id: order_row.id,
            idempotency_key: order_row.idempotency_key,
            state: order_row.state,
            items,
            version: order_row.version,
            created_at: order_row.created_at,
            updated_at: order_row.updated_at,
        }))
    }

    async fn update(&self, order: &Order) -> anyhow::Result<()> {
        let rows_affected = sqlx::query!(
            r#"
            UPDATE orders
            SET state = $1, version = $2, updated_at = $3
            WHERE id = $4 AND version = $5
            "#,
            order.state,
            order.version,
            order.updated_at,
            order.id,
            order.version - 1 // Optimistic locking: expect previous version
        )
        .execute(&self.pool)
        .await?;

        if rows_affected.rows_affected() == 0 {
            return Err(anyhow::anyhow!(
                "Order update failed: version mismatch or order not found"
            ));
        }

        Ok(())
    }

    fn pool(&self) -> &PgPool {
        &self.pool
    }
}

// Helper struct for querying order items
struct OrderItemRow {
    product_id: String,
    quantity: i32,
    unit_price: Option<f64>,
}

