use crate::db::models::Product;
use rust_decimal::Decimal;
use sqlx::{PgPool, QueryBuilder};

pub struct ProductCreateArgs<'a> {
    pub supplier_id: i64,
    pub name: &'a str,
    pub sku: &'a str,
    pub product_id: i64,
    pub barcode: &'a str,
    pub description: Option<&'a str>,
    pub tax_rate: i32,
    pub price: Decimal,
    pub stock_quantity: i32,
    pub category_id: i64,
    pub sub_category: Option<&'a str>,
}

pub struct ProductUpdateArgs<'a> {
    pub supplier_id: Option<i64>,
    pub name: Option<&'a str>,
    pub product_id: Option<i64>,
    pub barcode: Option<&'a str>,
    pub description: Option<&'a str>,
    pub tax_rate: Option<i32>,
    pub price: Option<Decimal>,
    pub category_id: Option<i64>,
    pub sub_category: Option<&'a str>,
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

    /// Get products with filters
    pub async fn find_with_filter(
        pool: &PgPool,
        page: i64,
        page_size: i64,
        search: Option<String>,
        search_key: Option<String>,
    ) -> Result<(Vec<Product>, i64), sqlx::Error> {
        let mut query_builder: QueryBuilder<sqlx::Postgres> =
            QueryBuilder::new("SELECT * FROM products WHERE is_active = true");
        let mut count_builder: QueryBuilder<sqlx::Postgres> =
            QueryBuilder::new("SELECT COUNT(*) FROM products WHERE is_active = true");

        if let Some(s) = search {
            if !s.is_empty() {
                let key = search_key.unwrap_or_else(|| "all".to_string());

                if key == "all" {
                    let term = format!("%{}%", s);

                    query_builder.push(" AND (name ILIKE ");
                    query_builder.push_bind(term.clone());
                    query_builder.push(" OR sku ILIKE ");
                    query_builder.push_bind(term.clone());
                    query_builder.push(" OR description ILIKE ");
                    query_builder.push_bind(term.clone());
                    query_builder.push(")");

                    count_builder.push(" AND (name ILIKE ");
                    count_builder.push_bind(term.clone());
                    count_builder.push(" OR sku ILIKE ");
                    count_builder.push_bind(term.clone());
                    count_builder.push(" OR description ILIKE ");
                    count_builder.push_bind(term);
                    count_builder.push(")");
                } else {
                    let allowed_cols = ["name", "sku", "description"];

                    let col = if allowed_cols.contains(&key.as_str()) {
                        key.as_str()
                    } else {
                        "name"
                    };

                    query_builder.push(format!(" AND {} ILIKE ", col));
                    count_builder.push(format!(" AND {} ILIKE ", col));
                    query_builder.push_bind(format!("%{}%", s));
                    count_builder.push_bind(format!("%{}%", s));
                }
            }
        }

        let count: i64 = count_builder.build_query_scalar().fetch_one(pool).await?;

        query_builder.push(" ORDER BY created_at DESC");

        if page > 0 && page_size > 0 {
            let offset = (page - 1) * page_size;
            query_builder.push(" LIMIT ");
            query_builder.push_bind(page_size);
            query_builder.push(" OFFSET ");
            query_builder.push_bind(offset);
        }

        let products = query_builder
            .build_query_as::<Product>()
            .fetch_all(pool)
            .await?;

        Ok((products, count))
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
            INSERT INTO products (supplier_id, name, sku, description, tax_rate, price, stock_quantity, category_id, sub_category, product_id, barcode)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
            RETURNING *
            "#,
            args.supplier_id,
            args.name,
            args.sku,
            args.description,
            args.tax_rate,
            args.price,
            args.stock_quantity,
            args.category_id,
            args.sub_category,
            args.product_id,
            args.barcode
        )
        .fetch_one(pool)
        .await
    }

    /// Bulk create products
    pub async fn create_bulk(
        pool: &PgPool,
        products: Vec<ProductCreateArgs<'_>>,
    ) -> Result<Vec<Product>, sqlx::Error> {
        let mut query_builder: QueryBuilder<sqlx::Postgres> = QueryBuilder::new(
            "INSERT INTO products (supplier_id, name, sku, description, tax_rate, price, stock_quantity, category_id, sub_category, product_id, barcode) "
        );

        query_builder.push_values(products, |mut b, product| {
            b.push_bind(product.supplier_id)
                .push_bind(product.name)
                .push_bind(product.sku)
                .push_bind(product.description)
                .push_bind(product.tax_rate)
                .push_bind(product.price)
                .push_bind(product.stock_quantity)
                .push_bind(product.category_id)
                .push_bind(product.sub_category)
                .push_bind(product.product_id)
                .push_bind(product.barcode);
        });

        query_builder.push(" RETURNING *");

        query_builder
            .build_query_as::<Product>()
            .fetch_all(pool)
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
                category_id = COALESCE($7, category_id),
                sub_category = COALESCE($8, sub_category),
                product_id = COALESCE($9, product_id),
                barcode = COALESCE($10, barcode)
            WHERE id = $1
            RETURNING *
            "#,
            id,
            args.supplier_id,
            args.name,
            args.description,
            args.tax_rate,
            args.price,
            args.category_id,
            args.sub_category,
            args.product_id,
            args.barcode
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

    /// Bulk delete products (soft delete)
    pub async fn delete_bulk(pool: &PgPool, ids: Vec<i64>) -> Result<(), sqlx::Error> {
        sqlx::query!(
            "UPDATE products SET is_active = false WHERE id = ANY($1)",
            &ids
        )
        .execute(pool)
        .await?;
        Ok(())
    }
}
