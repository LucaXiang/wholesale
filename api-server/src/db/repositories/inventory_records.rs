use crate::db::models::{InventoryRecord, InventoryRecordWithProduct};
use crate::dto::{CreateInventoryRecordRequest, UpdateInventoryRecordRequest};
use sqlx::{PgPool, Postgres, QueryBuilder};

pub struct InventoryRecordRepository;

impl InventoryRecordRepository {
    /// Get all inventory records
    pub async fn find_all(pool: &PgPool) -> Result<Vec<InventoryRecord>, sqlx::Error> {
        sqlx::query_as("SELECT * FROM inventory_records ORDER BY created_at DESC")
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
                    "quantity" => "ir.quantity::text ILIKE ",
                    "unit_price" => "ir.unit_price::text ILIKE ",
                    "total_price" => "ir.total_price::text ILIKE ",
                    "created_at" => "ir.created_at::text ILIKE ",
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
                "note" => "ir.note",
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

        query_builder.push(", ir.id DESC");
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
        sqlx::query_as("SELECT * FROM inventory_records WHERE id = $1")
            .bind(id)
            .fetch_optional(pool)
            .await
    }

    /// Get inventory records by product ID
    pub async fn find_by_product_id(
        pool: &PgPool,
        product_id: i64,
    ) -> Result<Vec<InventoryRecord>, sqlx::Error> {
        sqlx::query_as(
            "SELECT * FROM inventory_records WHERE product_id = $1 ORDER BY created_at DESC",
        )
        .bind(product_id)
        .fetch_all(pool)
        .await
    }

    /// Get inventory records by type (IN/OUT)
    pub async fn find_by_type(
        pool: &PgPool,
        record_type: &str,
    ) -> Result<Vec<InventoryRecord>, sqlx::Error> {
        sqlx::query_as(
            "SELECT * FROM inventory_records WHERE record_type = $1 ORDER BY created_at DESC",
        )
        .bind(record_type)
        .fetch_all(pool)
        .await
    }

    pub async fn create(
        pool: &PgPool,
        input: CreateInventoryRecordRequest,
    ) -> Result<InventoryRecord, sqlx::Error> {
        let mut tx = pool.begin().await?;
        // Serialize before sequence allocation, not after reading the current stock.
        sqlx::query("SELECT id FROM products WHERE id=$1 AND is_active FOR UPDATE")
            .bind(input.product_id)
            .fetch_one(&mut *tx)
            .await?;
        let id: i64 = sqlx::query_scalar(
            "INSERT INTO inventory_records
            (product_id, product_unit_id, record_type, quantity, unit_price, note)
            VALUES ($1,$2,$3,$4,$5,$6) RETURNING id",
        )
        .bind(input.product_id)
        .bind(input.product_unit_id)
        .bind(input.record_type)
        .bind(input.quantity)
        .bind(input.unit_price)
        .bind(input.note)
        .fetch_one(&mut *tx)
        .await?;
        Self::finish(tx, id).await
    }

    async fn lock_product(
        pool: &PgPool,
        id: i64,
    ) -> Result<sqlx::Transaction<'_, Postgres>, sqlx::Error> {
        let mut tx = pool.begin().await?;
        sqlx::query("SELECT id FROM products WHERE id=(SELECT product_id FROM inventory_records WHERE id=$1) FOR UPDATE")
            .bind(id).fetch_one(&mut *tx).await?;
        Ok(tx)
    }

    async fn finish(
        mut tx: sqlx::Transaction<'_, Postgres>,
        id: i64,
    ) -> Result<InventoryRecord, sqlx::Error> {
        // Read after the posting trigger has completed, while the product is locked.
        let record = sqlx::query_as("SELECT * FROM inventory_records WHERE id=$1")
            .bind(id)
            .fetch_one(&mut *tx)
            .await?;
        tx.commit().await?;
        Ok(record)
    }

    pub async fn update(
        pool: &PgPool,
        id: i64,
        input: UpdateInventoryRecordRequest,
    ) -> Result<InventoryRecord, sqlx::Error> {
        let mut tx = Self::lock_product(pool, id).await?;
        sqlx::query(
            "UPDATE inventory_records SET record_type=COALESCE($2,record_type),
            quantity=COALESCE($3,quantity), unit_price=COALESCE($4,unit_price),
            note=COALESCE($5,note) WHERE id=$1 RETURNING id",
        )
        .bind(id)
        .bind(input.record_type)
        .bind(input.quantity)
        .bind(input.unit_price)
        .bind(input.note)
        .fetch_one(&mut *tx)
        .await?;
        Self::finish(tx, id).await
    }

    pub async fn delete(pool: &PgPool, id: i64) -> Result<(), sqlx::Error> {
        let mut tx = Self::lock_product(pool, id).await?;
        sqlx::query("DELETE FROM inventory_records WHERE id=$1 RETURNING id")
            .bind(id)
            .fetch_one(&mut *tx)
            .await?;
        tx.commit().await
    }
}
