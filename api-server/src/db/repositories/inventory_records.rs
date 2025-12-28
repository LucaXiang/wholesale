use crate::db::models::{InventoryRecord, InventoryRecordWithProduct};
use rust_decimal::Decimal;
use sqlx::{PgPool, Postgres, QueryBuilder};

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

    /// Find inventory records with filter and pagination
    pub async fn find_with_filter(
        pool: &PgPool,
        page: i64,
        page_size: i64,
        search: Option<String>,
        search_key: Option<String>,
        sort_by: Option<String>,
        sort_order: Option<i32>, // 1 for asc, -1 for desc
    ) -> Result<(Vec<InventoryRecordWithProduct>, i64), sqlx::Error> {
        let base_query = r#"
            FROM inventory_records ir
            JOIN products p ON ir.product_id = p.id
            WHERE 1=1
        "#;

        let mut query_builder: QueryBuilder<Postgres> = QueryBuilder::new(
            r#"
            SELECT 
                ir.*,
                p.name as product_name,
                p.sku as product_sku
            "#,
        );
        query_builder.push(base_query);

        let mut count_builder: QueryBuilder<Postgres> = QueryBuilder::new("SELECT COUNT(*)");
        count_builder.push(base_query);

        // Prepare search pattern outside the block to extend its lifetime
        let search_pattern = search.clone().map(|s| format!("%{}%", s));

        // Add search condition
        if let Some(ref pattern) = search_pattern {
            let condition = " AND (";
            query_builder.push(condition);
            count_builder.push(condition);

            let clause = if let Some(key) = &search_key {
                match key.as_str() {
                    "product_name" => "p.name ILIKE ",
                    "product_sku" => "p.sku ILIKE ",
                    "record_type" => "ir.record_type ILIKE ",
                    "note" => "ir.note ILIKE ",
                    _ => "DEFAULT",
                }
            } else {
                "DEFAULT"
            };

            if clause == "DEFAULT" {
                query_builder.push("p.name ILIKE ");
                query_builder.push_bind(pattern);
                query_builder.push(" OR p.sku ILIKE ");
                query_builder.push_bind(pattern);
                query_builder.push(" OR ir.record_type ILIKE ");
                query_builder.push_bind(pattern);
                query_builder.push(" OR ir.note ILIKE ");
                query_builder.push_bind(pattern);

                count_builder.push("p.name ILIKE ");
                count_builder.push_bind(pattern);
                count_builder.push(" OR p.sku ILIKE ");
                count_builder.push_bind(pattern);
                count_builder.push(" OR ir.record_type ILIKE ");
                count_builder.push_bind(pattern);
                count_builder.push(" OR ir.note ILIKE ");
                count_builder.push_bind(pattern);
            } else {
                query_builder.push(clause);
                query_builder.push_bind(pattern);

                count_builder.push(clause);
                count_builder.push_bind(pattern);
            }

            query_builder.push(")");
            count_builder.push(")");
        }

        // Get total count
        let total: i64 = count_builder.build_query_scalar().fetch_one(pool).await?;

        // Add ordering
        if let Some(sort_col) = sort_by {
            let sort_field = match sort_col.as_str() {
                "product_name" => "p.name",
                "product_sku" => "p.sku",
                "record_type" => "ir.record_type",
                "quantity" => "ir.quantity",
                "unit_price" => "ir.unit_price",
                "total_price" => "ir.total_price",
                "created_at" => "ir.created_at",
                _ => "ir.created_at",
            };

            query_builder.push(format!(" ORDER BY {} ", sort_field));
            if sort_order.unwrap_or(1) == 1 {
                query_builder.push("ASC");
            } else {
                query_builder.push("DESC");
            }
        } else {
            query_builder.push(" ORDER BY ir.created_at DESC");
        }

        // Pagination
        if page > 0 && page_size > 0 {
            let offset = (page - 1) * page_size;
            query_builder.push(" LIMIT ");
            query_builder.push_bind(page_size);
            query_builder.push(" OFFSET ");
            query_builder.push_bind(offset);
        }

        let items = query_builder
            .build_query_as::<InventoryRecordWithProduct>()
            .fetch_all(pool)
            .await?;

        Ok((items, total))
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
    pub async fn delete_tx<'a, E>(executor: E, id: i64) -> Result<(), sqlx::Error>
    where
        E: sqlx::Executor<'a, Database = sqlx::Postgres>,
    {
        sqlx::query!("DELETE FROM inventory_records WHERE id = $1", id)
            .execute(executor)
            .await?;
        Ok(())
    }
}
