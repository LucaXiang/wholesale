use crate::db::models::TierPrice;
use crate::impl_soft_delete;
use rust_decimal::Decimal;
use sqlx::PgPool;

pub struct TierPriceCreateArgs {
    pub product_unit_id: i64,
    pub min_quantity: i32,
    pub price: Decimal,
}

pub struct TierPriceUpdateArgs {
    pub min_quantity: Option<i32>,
    pub price: Option<Decimal>,
    pub is_active: Option<bool>,
}

pub struct TierPriceRepository;

impl TierPriceRepository {
    /// Get all tier prices for a product unit
    pub async fn find_by_product_unit<'a>(
        pool: impl sqlx::Executor<'a, Database = sqlx::Postgres>,
        product_unit_id: i64,
    ) -> Result<Vec<TierPrice>, sqlx::Error> {
        sqlx::query_as!(
            TierPrice,
            r#"
            SELECT * FROM tier_prices
            WHERE product_unit_id = $1 AND is_active = true
            ORDER BY min_quantity ASC
            "#,
            product_unit_id
        )
        .fetch_all(pool)
        .await
    }

    /// Get all tier prices for multiple product units
    pub async fn find_by_product_unit_ids(
        pool: &PgPool,
        product_unit_ids: &[i64],
    ) -> Result<Vec<TierPrice>, sqlx::Error> {
        if product_unit_ids.is_empty() {
            return Ok(Vec::new());
        }

        sqlx::query_as!(
            TierPrice,
            r#"
            SELECT * FROM tier_prices
            WHERE product_unit_id = ANY($1) AND is_active = true
            ORDER BY product_unit_id, min_quantity ASC
            "#,
            product_unit_ids
        )
        .fetch_all(pool)
        .await
    }

    /// Get tier price by ID
    pub async fn find_by_id(pool: &PgPool, id: i64) -> Result<Option<TierPrice>, sqlx::Error> {
        sqlx::query_as!(TierPrice, "SELECT * FROM tier_prices WHERE id = $1", id)
            .fetch_optional(pool)
            .await
    }

    /// Get the applicable tier price for a given quantity
    /// Returns the tier with the highest min_quantity that doesn't exceed the given quantity
    pub async fn find_applicable_tier(
        pool: &PgPool,
        product_unit_id: i64,
        quantity: i32,
    ) -> Result<Option<TierPrice>, sqlx::Error> {
        sqlx::query_as!(
            TierPrice,
            r#"
            SELECT * FROM tier_prices
            WHERE product_unit_id = $1
              AND min_quantity <= $2
              AND is_active = true
            ORDER BY min_quantity DESC
            LIMIT 1
            "#,
            product_unit_id,
            quantity
        )
        .fetch_optional(pool)
        .await
    }

    /// Get all tier prices across all product units
    pub async fn find_all(pool: &PgPool) -> Result<Vec<TierPrice>, sqlx::Error> {
        sqlx::query_as!(
            TierPrice,
            "SELECT * FROM tier_prices WHERE is_active = true ORDER BY product_unit_id, min_quantity ASC"
        )
        .fetch_all(pool)
        .await
    }

    /// Create new tier price
    pub async fn create(
        pool: &PgPool,
        args: TierPriceCreateArgs,
    ) -> Result<TierPrice, sqlx::Error> {
        sqlx::query_as!(
            TierPrice,
            r#"
            INSERT INTO tier_prices (product_unit_id, min_quantity, price)
            VALUES ($1, $2, $3)
            RETURNING *
            "#,
            args.product_unit_id,
            args.min_quantity,
            args.price
        )
        .fetch_one(pool)
        .await
    }

    pub async fn create_batch(
        pool: &PgPool,
        product_unit_id: i64,
        tiers: Vec<(i32, Decimal)>,
    ) -> Result<Vec<TierPrice>, sqlx::Error> {
        let mut tx = pool.begin().await?;
        let prices = Self::insert_tiers(&mut tx, product_unit_id, tiers).await?;
        tx.commit().await?;
        Ok(prices)
    }

    pub async fn insert_tiers(
        conn: &mut sqlx::PgConnection,
        product_unit_id: i64,
        tiers: Vec<(i32, Decimal)>,
    ) -> Result<Vec<TierPrice>, sqlx::Error> {
        let (quantities, prices): (Vec<_>, Vec<_>) = tiers.into_iter().unzip();
        sqlx::query_as::<_, TierPrice>(
            "INSERT INTO tier_prices (product_unit_id,min_quantity,price)
        SELECT $1,quantity,price FROM unnest($2::integer[],$3::numeric[]) AS t(quantity,price)
        ORDER BY quantity RETURNING *",
        )
        .bind(product_unit_id)
        .bind(quantities)
        .bind(prices)
        .fetch_all(conn)
        .await
    }

    /// Update tier price
    pub async fn update(
        pool: &PgPool,
        id: i64,
        args: TierPriceUpdateArgs,
    ) -> Result<TierPrice, sqlx::Error> {
        sqlx::query_as!(
            TierPrice,
            r#"
            UPDATE tier_prices
            SET
                min_quantity = COALESCE($1, min_quantity),
                price = COALESCE($2, price),
                is_active = COALESCE($3, is_active)
            WHERE id = $4
            RETURNING *
            "#,
            args.min_quantity,
            args.price,
            args.is_active,
            id
        )
        .fetch_one(pool)
        .await
    }

    /// Delete all tier prices for a product unit (hard delete)
    pub async fn delete_by_product_unit(
        pool: &mut sqlx::PgConnection,
        product_unit_id: i64,
    ) -> Result<(), sqlx::Error> {
        sqlx::query!(
            "DELETE FROM tier_prices WHERE product_unit_id = $1",
            product_unit_id
        )
        .execute(pool)
        .await?;
        Ok(())
    }
}

// Implement hard delete methods using macro
impl_soft_delete!(TierPriceRepository, "tier_prices");
