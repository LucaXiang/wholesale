use crate::db::models::Product;
use rust_decimal::Decimal;
use sqlx::PgPool;

pub struct ProductCreateArgs<'a> {
    pub supplier_id: i64,
    pub name: &'a str,
    pub sku: &'a str,
    pub description: Option<&'a str>,
    pub tax_rate: i32,
    pub price: Decimal,
    pub stock_quantity: i32,
    pub category: Option<&'a str>,
}

pub struct ProductUpdateArgs<'a> {
    pub supplier_id: Option<i64>,
    pub name: Option<&'a str>,
    pub description: Option<&'a str>,
    pub tax_rate: Option<i32>,
    pub price: Option<Decimal>,
    pub category: Option<&'a str>,
}

pub struct ProductRepository;

impl ProductRepository {
    /// Get all active products
    pub async fn find_all(pool: &PgPool) -> Result<Vec<Product>, sqlx::Error> {
        sqlx::query_as!(
            Product,
            "SELECT * FROM products WHERE is_active = true ORDER BY created_at DESC"
        )
        .fetch_all(pool)
        .await
    }

    /// Get product by ID
    pub async fn find_by_id(pool: &PgPool, id: i64) -> Result<Option<Product>, sqlx::Error> {
        sqlx::query_as!(Product, "SELECT * FROM products WHERE id = $1", id)
            .fetch_optional(pool)
            .await
    }

    /// Get product by SKU
    pub async fn find_by_sku(pool: &PgPool, sku: &str) -> Result<Option<Product>, sqlx::Error> {
        sqlx::query_as!(Product, "SELECT * FROM products WHERE sku = $1", sku)
            .fetch_optional(pool)
            .await
    }

    /// Get products by supplier ID
    pub async fn find_by_supplier_id(
        pool: &PgPool,
        supplier_id: i64,
    ) -> Result<Vec<Product>, sqlx::Error> {
        sqlx::query_as!(
            Product,
            "SELECT * FROM products WHERE supplier_id = $1 AND is_active = true ORDER BY created_at DESC",
            supplier_id
        )
        .fetch_all(pool)
        .await
    }

    /// Create new product
    pub async fn create(
        pool: &PgPool,
        args: ProductCreateArgs<'_>,
    ) -> Result<Product, sqlx::Error> {
        sqlx::query_as!(
            Product,
            r#"
            INSERT INTO products (supplier_id, name, sku, description, tax_rate, price, stock_quantity, category)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            RETURNING *
            "#,
            args.supplier_id,
            args.name,
            args.sku,
            args.description,
            args.tax_rate,
            args.price,
            args.stock_quantity,
            args.category
        )
        .fetch_one(pool)
        .await
    }

    /// Update product
    pub async fn update(
        pool: &PgPool,
        id: i64,
        args: ProductUpdateArgs<'_>,
    ) -> Result<Product, sqlx::Error> {
        sqlx::query_as!(
            Product,
            r#"
            UPDATE products
            SET supplier_id = COALESCE($2, supplier_id),
                name = COALESCE($3, name),
                description = COALESCE($4, description),
                tax_rate = COALESCE($5, tax_rate),
                price = COALESCE($6, price),
                category = COALESCE($7, category)
            WHERE id = $1
            RETURNING *
            "#,
            id,
            args.supplier_id,
            args.name,
            args.description,
            args.tax_rate,
            args.price,
            args.category
        )
        .fetch_one(pool)
        .await
    }

    /// Update stock quantity
    pub async fn update_stock(
        pool: &PgPool,
        id: i64,
        quantity_delta: i32,
    ) -> Result<Product, sqlx::Error> {
        sqlx::query_as!(
            Product,
            r#"
            UPDATE products
            SET stock_quantity = stock_quantity + $2
            WHERE id = $1
            RETURNING *
            "#,
            id,
            quantity_delta
        )
        .fetch_one(pool)
        .await
    }

    /// Delete product (soft delete)
    pub async fn delete(pool: &PgPool, id: i64) -> Result<(), sqlx::Error> {
        sqlx::query!("UPDATE products SET is_active = false WHERE id = $1", id)
            .execute(pool)
            .await?;
        Ok(())
    }
}
