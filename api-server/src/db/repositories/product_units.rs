use crate::db::models::ProductUnit;
use rust_decimal::Decimal;
use sqlx::PgPool;

pub struct ProductUnitCreateArgs<'a> {
    pub product_id: i64,
    pub unit_name: &'a str,
    pub barcode: Option<&'a str>,
    pub conversion_factor: Decimal,
    pub level: i32,
    pub description: Option<&'a str>,
    pub price_multiplier: Option<Decimal>,
    pub is_purchasable: Option<bool>,
    pub is_salable: Option<bool>,
    pub is_default: Option<bool>,
}

pub struct ProductUnitUpdateArgs<'a> {
    pub unit_name: Option<&'a str>,
    pub barcode: Option<&'a str>,
    pub conversion_factor: Option<Decimal>,
    pub level: Option<i32>,
    pub description: Option<&'a str>,
    pub price_multiplier: Option<Decimal>,
    pub is_purchasable: Option<bool>,
    pub is_salable: Option<bool>,
    pub is_default: Option<bool>,
    pub is_active: Option<bool>,
}

pub struct ProductUnitRepository;

impl ProductUnitRepository {
    /// Get all units for a product
    pub async fn find_by_product_id(
        pool: &PgPool,
        product_id: i64,
    ) -> Result<Vec<ProductUnit>, sqlx::Error> {
        sqlx::query_as!(
            ProductUnit,
            r#"
            SELECT
                id,
                product_id,
                unit_name,
                barcode,
                conversion_factor as "conversion_factor!: _",
                level,
                description,
                price_multiplier as "price_multiplier!: _",
                is_purchasable as "is_purchasable!",
                is_salable as "is_salable!",
                is_default as "is_default!",
                is_active as "is_active!",
                created_at,
                updated_at
            FROM product_units
            WHERE product_id = $1 AND is_active = true
            ORDER BY level ASC
            "#,
            product_id
        )
        .fetch_all(pool)
        .await
    }

    /// Get unit by ID
    pub async fn find_by_id(
        pool: &PgPool,
        id: i64,
    ) -> Result<Option<ProductUnit>, sqlx::Error> {
        sqlx::query_as!(
            ProductUnit,
            r#"
            SELECT
                id,
                product_id,
                unit_name,
                barcode,
                conversion_factor as "conversion_factor!: _",
                level,
                description,
                price_multiplier as "price_multiplier!: _",
                is_purchasable as "is_purchasable!",
                is_salable as "is_salable!",
                is_default as "is_default!",
                is_active as "is_active!",
                created_at,
                updated_at
            FROM product_units
            WHERE id = $1
            "#,
            id
        )
        .fetch_optional(pool)
        .await
    }

    /// Get unit by barcode
    pub async fn find_by_barcode(
        pool: &PgPool,
        barcode: &str,
    ) -> Result<Option<ProductUnit>, sqlx::Error> {
        sqlx::query_as!(
            ProductUnit,
            r#"
            SELECT
                id,
                product_id,
                unit_name,
                barcode,
                conversion_factor as "conversion_factor!: _",
                level,
                description,
                price_multiplier as "price_multiplier!: _",
                is_purchasable as "is_purchasable!",
                is_salable as "is_salable!",
                is_default as "is_default!",
                is_active as "is_active!",
                created_at,
                updated_at
            FROM product_units
            WHERE barcode = $1
            "#,
            barcode
        )
        .fetch_optional(pool)
        .await
    }

    /// Get default unit for a product
    pub async fn find_default_by_product_id(
        pool: &PgPool,
        product_id: i64,
    ) -> Result<Option<ProductUnit>, sqlx::Error> {
        sqlx::query_as!(
            ProductUnit,
            r#"
            SELECT
                id,
                product_id,
                unit_name,
                barcode,
                conversion_factor as "conversion_factor!: _",
                level,
                description,
                price_multiplier as "price_multiplier!: _",
                is_purchasable as "is_purchasable!",
                is_salable as "is_salable!",
                is_default as "is_default!",
                is_active as "is_active!",
                created_at,
                updated_at
            FROM product_units
            WHERE product_id = $1 AND is_default = true AND is_active = true
            "#,
            product_id
        )
        .fetch_optional(pool)
        .await
    }

    /// Create new product unit
    pub async fn create(
        pool: &PgPool,
        args: ProductUnitCreateArgs<'_>,
    ) -> Result<ProductUnit, sqlx::Error> {
        let price_multiplier = args.price_multiplier.unwrap_or(Decimal::ONE);
        let is_purchasable = args.is_purchasable.unwrap_or(true);
        let is_salable = args.is_salable.unwrap_or(true);
        let is_default = args.is_default.unwrap_or(false);

        sqlx::query_as!(
            ProductUnit,
            r#"
            INSERT INTO product_units (
                product_id,
                unit_name,
                barcode,
                conversion_factor,
                level,
                description,
                price_multiplier,
                is_purchasable,
                is_salable,
                is_default
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
            RETURNING
                id,
                product_id,
                unit_name,
                barcode,
                conversion_factor as "conversion_factor!: _",
                level,
                description,
                price_multiplier as "price_multiplier!: _",
                is_purchasable as "is_purchasable!",
                is_salable as "is_salable!",
                is_default as "is_default!",
                is_active as "is_active!",
                created_at,
                updated_at
            "#,
            args.product_id,
            args.unit_name,
            args.barcode,
            args.conversion_factor,
            args.level,
            args.description,
            price_multiplier,
            is_purchasable,
            is_salable,
            is_default
        )
        .fetch_one(pool)
        .await
    }

    /// Update product unit
    pub async fn update(
        pool: &PgPool,
        id: i64,
        args: ProductUnitUpdateArgs<'_>,
    ) -> Result<ProductUnit, sqlx::Error> {
        sqlx::query_as!(
            ProductUnit,
            r#"
            UPDATE product_units
            SET
                unit_name = COALESCE($2, unit_name),
                barcode = COALESCE($3, barcode),
                conversion_factor = COALESCE($4, conversion_factor),
                level = COALESCE($5, level),
                description = COALESCE($6, description),
                price_multiplier = COALESCE($7, price_multiplier),
                is_purchasable = COALESCE($8, is_purchasable),
                is_salable = COALESCE($9, is_salable),
                is_default = COALESCE($10, is_default),
                is_active = COALESCE($11, is_active),
                updated_at = NOW()
            WHERE id = $1
            RETURNING
                id,
                product_id,
                unit_name,
                barcode,
                conversion_factor as "conversion_factor!: _",
                level,
                description,
                price_multiplier as "price_multiplier!: _",
                is_purchasable as "is_purchasable!",
                is_salable as "is_salable!",
                is_default as "is_default!",
                is_active as "is_active!",
                created_at,
                updated_at
            "#,
            id,
            args.unit_name,
            args.barcode,
            args.conversion_factor,
            args.level,
            args.description,
            args.price_multiplier,
            args.is_purchasable,
            args.is_salable,
            args.is_default,
            args.is_active
        )
        .fetch_one(pool)
        .await
    }

    /// Delete product unit (soft delete)
    pub async fn delete(pool: &PgPool, id: i64) -> Result<(), sqlx::Error> {
        sqlx::query!("UPDATE product_units SET is_active = false WHERE id = $1", id)
            .execute(pool)
            .await?;
        Ok(())
    }

    /// Delete all units for a product (soft delete)
    pub async fn delete_by_product_id(pool: &PgPool, product_id: i64) -> Result<(), sqlx::Error> {
        sqlx::query!(
            "UPDATE product_units SET is_active = false WHERE product_id = $1",
            product_id
        )
        .execute(pool)
        .await?;
        Ok(())
    }

    /// Batch create product units
    pub async fn create_batch(
        pool: &PgPool,
        units: Vec<ProductUnitCreateArgs<'_>>,
    ) -> Result<Vec<ProductUnit>, sqlx::Error> {
        let mut result = Vec::new();
        for args in units {
            let unit = Self::create(pool, args).await?;
            result.push(unit);
        }
        Ok(result)
    }
}
