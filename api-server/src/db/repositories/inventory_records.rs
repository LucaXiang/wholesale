use crate::db::models::InventoryRecord;
use rust_decimal::Decimal;
use sqlx::PgPool;

pub struct InventoryRecordCreateArgs<'a> {
    pub product_id: i64,
    pub record_type: &'a str,
    pub quantity: i32,
    pub unit_price: Decimal,
    pub total_price: Decimal,
    pub note: Option<&'a str>,
}

pub struct InventoryRecordUpdateArgs<'a> {
    pub record_type: Option<&'a str>,
    pub quantity: Option<i32>,
    pub unit_price: Option<Decimal>,
    pub total_price: Option<Decimal>,
    pub note: Option<&'a str>,
}

pub struct InventoryRecordRepository;

impl InventoryRecordRepository {
    /// Get all inventory records
    pub async fn find_all(pool: &PgPool) -> Result<Vec<InventoryRecord>, sqlx::Error> {
        sqlx::query_as!(
            InventoryRecord,
            "SELECT * FROM inventory_records ORDER BY created_at DESC"
        )
        .fetch_all(pool)
        .await
    }

    /// Get inventory record by ID
    pub async fn find_by_id(
        pool: &PgPool,
        id: i64,
    ) -> Result<Option<InventoryRecord>, sqlx::Error> {
        sqlx::query_as!(
            InventoryRecord,
            "SELECT * FROM inventory_records WHERE id = $1",
            id
        )
        .fetch_optional(pool)
        .await
    }

    /// Get inventory records by product ID
    pub async fn find_by_product_id(
        pool: &PgPool,
        product_id: i64,
    ) -> Result<Vec<InventoryRecord>, sqlx::Error> {
        sqlx::query_as!(
            InventoryRecord,
            "SELECT * FROM inventory_records WHERE product_id = $1 ORDER BY created_at DESC",
            product_id
        )
        .fetch_all(pool)
        .await
    }

    /// Get inventory records by type (IN/OUT)
    pub async fn find_by_type(
        pool: &PgPool,
        record_type: &str,
    ) -> Result<Vec<InventoryRecord>, sqlx::Error> {
        sqlx::query_as!(
            InventoryRecord,
            "SELECT * FROM inventory_records WHERE record_type = $1 ORDER BY created_at DESC",
            record_type
        )
        .fetch_all(pool)
        .await
    }

    /// Create new inventory record
    pub async fn create(
        pool: &PgPool,
        args: InventoryRecordCreateArgs<'_>,
    ) -> Result<InventoryRecord, sqlx::Error> {
        Self::create_tx(pool, args).await
    }

    /// Create new inventory record (transaction-aware version)
    pub async fn create_tx<'a, E>(
        executor: E,
        args: InventoryRecordCreateArgs<'_>,
    ) -> Result<InventoryRecord, sqlx::Error>
    where
        E: sqlx::Executor<'a, Database = sqlx::Postgres>,
    {
        sqlx::query_as!(
            InventoryRecord,
            r#"
            INSERT INTO inventory_records (product_id, record_type, quantity, unit_price, total_price, note)
            VALUES ($1, $2, $3, $4, $5, $6)
            RETURNING *
            "#,
            args.product_id,
            args.record_type,
            args.quantity,
            args.unit_price,
            args.total_price,
            args.note
        )
        .fetch_one(executor)
        .await
    }

    /// Update inventory record
    pub async fn update(
        pool: &PgPool,
        id: i64,
        args: InventoryRecordUpdateArgs<'_>,
    ) -> Result<InventoryRecord, sqlx::Error> {
        Self::update_tx(pool, id, args).await
    }

    /// Update inventory record (transaction-aware version)
    pub async fn update_tx<'a, E>(
        executor: E,
        id: i64,
        args: InventoryRecordUpdateArgs<'_>,
    ) -> Result<InventoryRecord, sqlx::Error>
    where
        E: sqlx::Executor<'a, Database = sqlx::Postgres>,
    {
        sqlx::query_as!(
            InventoryRecord,
            r#"
            UPDATE inventory_records
            SET record_type = COALESCE($2, record_type),
                quantity = COALESCE($3, quantity),
                unit_price = COALESCE($4, unit_price),
                total_price = COALESCE($5, total_price),
                note = COALESCE($6, note)
            WHERE id = $1
            RETURNING *
            "#,
            id,
            args.record_type,
            args.quantity,
            args.unit_price,
            args.total_price,
            args.note
        )
        .fetch_one(executor)
        .await
    }

    /// Delete inventory record (hard delete - for corrections)
    pub async fn delete(pool: &PgPool, id: i64) -> Result<(), sqlx::Error> {
        Self::delete_tx(pool, id).await
    }

    /// Delete inventory record (transaction-aware version)
    pub async fn delete_tx<'a, E>(
        executor: E,
        id: i64,
    ) -> Result<(), sqlx::Error>
    where
        E: sqlx::Executor<'a, Database = sqlx::Postgres>,
    {
        sqlx::query!("DELETE FROM inventory_records WHERE id = $1", id)
            .execute(executor)
            .await?;
        Ok(())
    }
}
