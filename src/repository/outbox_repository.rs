use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

/// Represents an event in the transactional outbox
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutboxEvent {
    pub id: Uuid,
    pub event_type: String,
    pub payload: serde_json::Value,
    pub order_id: Uuid,
    pub created_at: DateTime<Utc>,
    pub dispatched_at: Option<DateTime<Utc>>,
}

/// Repository trait for the transactional outbox
#[async_trait]
pub trait OutboxRepository: Send + Sync {
    /// Saves an event to the outbox (must be called within a transaction)
    async fn save(&self, tx: &mut sqlx::Transaction<'_, sqlx::Postgres>, event: &OutboxEvent) -> anyhow::Result<()>;
    
    /// Retrieves pending (undispatched) events
    async fn find_pending(&self, limit: i64) -> anyhow::Result<Vec<OutboxEvent>>;
    
    /// Marks an event as dispatched
    async fn mark_dispatched(&self, event_id: Uuid) -> anyhow::Result<()>;
}

/// PostgreSQL implementation of OutboxRepository
pub struct PostgresOutboxRepository {
    pool: PgPool,
}

impl PostgresOutboxRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl OutboxRepository for PostgresOutboxRepository {
    async fn save(
        &self,
        tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
        event: &OutboxEvent,
    ) -> anyhow::Result<()> {
        sqlx::query!(
            r#"
            INSERT INTO outbox_events (id, event_type, payload, order_id, created_at)
            VALUES ($1, $2, $3, $4, $5)
            "#,
            event.id,
            event.event_type,
            event.payload,
            event.order_id,
            event.created_at
        )
        .execute(&mut **tx)
        .await?;

        Ok(())
    }

    async fn find_pending(&self, limit: i64) -> anyhow::Result<Vec<OutboxEvent>> {
        let rows = sqlx::query_as!(
            OutboxEventRow,
            r#"
            SELECT id, event_type, payload, order_id, created_at, dispatched_at
            FROM outbox_events
            WHERE dispatched_at IS NULL
            ORDER BY created_at ASC
            LIMIT $1
            "#,
            limit
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(rows
            .into_iter()
            .map(|row| OutboxEvent {
                id: row.id,
                event_type: row.event_type,
                payload: row.payload,
                order_id: row.order_id,
                created_at: row.created_at,
                dispatched_at: row.dispatched_at,
            })
            .collect())
    }

    async fn mark_dispatched(&self, event_id: Uuid) -> anyhow::Result<()> {
        sqlx::query!(
            r#"
            UPDATE outbox_events
            SET dispatched_at = $1
            WHERE id = $2
            "#,
            Utc::now(),
            event_id
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}

// Helper struct for querying outbox events
struct OutboxEventRow {
    id: Uuid,
    event_type: String,
    payload: serde_json::Value,
    order_id: Uuid,
    created_at: DateTime<Utc>,
    dispatched_at: Option<DateTime<Utc>>,
}


