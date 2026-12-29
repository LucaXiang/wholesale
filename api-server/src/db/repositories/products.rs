use crate::db::models::{Product, ProductWithRelations};
use crate::db::repositories::SearchableRepository;
use crate::impl_soft_delete;
use rust_decimal::Decimal;
use sqlx::{PgPool, QueryBuilder};

pub struct ProductCreateArgs<'a> {
    pub supplier_id: i64,
    pub name: &'a str,
    pub sku: &'a str,
    pub product_id: i64,
    pub barcode: Option<&'a str>,
    pub description: Option<&'a str>,
    pub tax_rate: i32,
    pub price: Decimal,
    pub stock_quantity: i32,
    pub category_id: i64,
    pub sub_category: Option<&'a str>,
    pub base_unit: &'a str,
    pub name_es: Option<&'a str>,
    pub cost_price: Decimal,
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
    pub base_unit: Option<&'a str>,
    pub name_es: Option<&'a str>,
    pub cost_price: Option<Decimal>,
}

pub struct ProductRepository;

// Implement SearchableRepository trait for common search/filter logic
impl SearchableRepository for ProductRepository {
    type Model = Product;

    fn table_name() -> &'static str {
        "products"
    }

    fn searchable_columns() -> &'static [&'static str] {
        &["name", "sku", "description"]
    }
}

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

    // find_with_filter is now provided by SearchableRepository trait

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

    /// Batch check if SKUs exist (for bulk creation validation)
    pub async fn find_by_skus(pool: &PgPool, skus: &[String]) -> Result<Vec<Product>, sqlx::Error> {
        sqlx::query_as!(Product, "SELECT * FROM products WHERE sku = ANY($1)", skus)
            .fetch_all(pool)
            .await
    }

    /// Batch check if barcodes exist (for bulk creation validation)
    pub async fn find_by_barcodes(
        pool: &PgPool,
        barcodes: &[String],
    ) -> Result<Vec<Product>, sqlx::Error> {
        sqlx::query_as!(
            Product,
            "SELECT * FROM products WHERE barcode = ANY($1)",
            barcodes
        )
        .fetch_all(pool)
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

    /// Find products with filter and relations (supplier_name, category_name)
    /// Optimized query with JOIN to avoid N+1 queries
    pub async fn find_with_filter_and_relations(
        pool: &PgPool,
        page: i64,
        page_size: i64,
        search: Option<String>,
        search_key: Option<String>,
        sort_by: Option<String>,
        sort_order: Option<i32>,
    ) -> Result<(Vec<ProductWithRelations>, i64), sqlx::Error> {
        let searchable_columns = [
            "p.name",
            "p.name_es",
            "p.sku",
            "p.barcode",
            "p.description",
            "p.product_id::text",
            "s.name",
            "c.name",
        ];

        let mut query_builder = QueryBuilder::new(
            r#"
            SELECT
                p.id, p.supplier_id, p.name, p.sku, p.product_id, p.barcode,
                p.description, p.tax_rate, p.price, p.stock_quantity,
                p.category_id, p.sub_category, p.base_unit, p.is_active, p.created_at, p.updated_at,
                p.name_es, p.cost_price,
                s.name as supplier_name,
                c.name as category_name
            FROM products p
            INNER JOIN suppliers s ON p.supplier_id = s.id
            INNER JOIN categories c ON p.category_id = c.id
            WHERE p.is_active = true
            "#,
        );

        let mut count_builder = QueryBuilder::new(
            r#"
            SELECT COUNT(*)
            FROM products p
            INNER JOIN suppliers s ON p.supplier_id = s.id
            INNER JOIN categories c ON p.category_id = c.id
            WHERE p.is_active = true
            "#,
        );

        // Apply search filters
        if let Some(s) = search
            && !s.is_empty()
        {
            let key = search_key.unwrap_or_else(|| "all".to_string());
            let term = format!("%{}%", s);

            if key == "id" {
                let id = s.parse::<i64>().unwrap_or(-1);
                query_builder.push(" AND p.id = ").push_bind(id);
                count_builder.push(" AND p.id = ").push_bind(id);
            } else if key == "all" {
                // Search across all columns
                query_builder.push(" AND (");
                count_builder.push(" AND (");

                for (i, col) in searchable_columns.iter().enumerate() {
                    if i > 0 {
                        query_builder.push(" OR ");
                        count_builder.push(" OR ");
                    }
                    query_builder.push(format!("{} ILIKE ", col));
                    query_builder.push_bind(term.clone());
                    count_builder.push(format!("{} ILIKE ", col));
                    count_builder.push_bind(term.clone());
                }

                query_builder.push(")");
                count_builder.push(")");
            } else {
                // Search specific column
                let col = match key.as_str() {
                    "sku" => "p.sku",
                    "name_es" => "p.name_es",
                    "barcode" => "p.barcode",
                    "product_id" => "p.product_id::text",
                    "supplier_name" => "s.name",
                    "category_name" => "c.name",
                    "description" => "p.description",
                    "price" => "p.price::text",
                    "cost_price" => "p.cost_price::text",
                    "created_at" => "p.created_at::text",
                    "stock_quantity" => "p.stock_quantity::text",
                    "base_unit" => "p.base_unit",
                    _ => "p.name",
                };

                query_builder.push(format!(" AND {} ILIKE ", col));
                query_builder.push_bind(term.clone());
                count_builder.push(format!(" AND {} ILIKE ", col));
                count_builder.push_bind(term);
            }
        }

        // Get total count
        let total: i64 = count_builder.build_query_scalar().fetch_one(pool).await?;

        // Add ordering
        if let Some(sort_by) = sort_by {
            let sort_col = match sort_by.as_str() {
                "product_id" => "p.product_id",
                "barcode" => "p.barcode",
                "sku" => "p.sku",
                "name" => "p.name",
                "category_name" => "c.name",
                "supplier_name" => "s.name",
                "price" => "p.price",
                "cost_price" => "p.cost_price",
                "stock_quantity" => "p.stock_quantity",
                "created_at" => "p.created_at",
                _ => "p.created_at",
            };

            query_builder.push(" ORDER BY ");
            query_builder.push(sort_col);

            if sort_order.unwrap_or(1) == 1 {
                query_builder.push(" ASC");
            } else {
                query_builder.push(" DESC");
            }
        } else {
            query_builder.push(" ORDER BY p.created_at DESC");
        }

        query_builder.push(", p.id DESC");
        if page > 0 && page_size > 0 {
            let offset = (page - 1) * page_size;
            query_builder.push(" LIMIT ");
            query_builder.push_bind(page_size);
            query_builder.push(" OFFSET ");
            query_builder.push_bind(offset);
        }

        // Execute query
        let items = query_builder
            .build_query_as::<ProductWithRelations>()
            .fetch_all(pool)
            .await?;

        Ok((items, total))
    }

    async fn create_base_units(
        tx: &mut sqlx::PgConnection,
        ids: &[i64],
    ) -> Result<(), sqlx::Error> {
        sqlx::query(
            "INSERT INTO product_units
            (product_id,unit_name,barcode,conversion_factor,is_default,description)
            SELECT id, base_unit, barcode, 1, TRUE, '默认基础单位'
            FROM products WHERE id=ANY($1)",
        )
        .bind(ids)
        .execute(tx)
        .await?;
        Ok(())
    }

    /// Create new product
    pub async fn create(
        pool: &PgPool,
        args: ProductCreateArgs<'_>,
    ) -> Result<Product, sqlx::Error> {
        let mut tx = pool.begin().await?;
        let product=sqlx::query_as!(
            Product,
            r#"
            INSERT INTO products (supplier_id, name, sku, description, tax_rate, price, stock_quantity, category_id, sub_category, product_id, barcode, base_unit, name_es, cost_price)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)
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
            args.barcode,
            args.base_unit,
            args.name_es,
            args.cost_price
        )
        .fetch_one(&mut *tx).await?;
        Self::create_base_units(&mut tx, &[product.id]).await?;
        tx.commit().await?;
        Ok(product)
    }

    /// Bulk create products
    pub async fn create_bulk(
        pool: &PgPool,
        products: Vec<ProductCreateArgs<'_>>,
    ) -> Result<Vec<Product>, sqlx::Error> {
        let mut query_builder: QueryBuilder<sqlx::Postgres> = QueryBuilder::new(
            "INSERT INTO products (supplier_id, name, sku, description, tax_rate, price, stock_quantity, category_id, sub_category, product_id, barcode, base_unit, name_es, cost_price) ",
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
                .push_bind(product.barcode)
                .push_bind(product.base_unit)
                .push_bind(product.name_es)
                .push_bind(product.cost_price);
        });

        query_builder.push(" RETURNING *");

        let mut tx = pool.begin().await?;
        let rows = query_builder
            .build_query_as::<Product>()
            .fetch_all(&mut *tx)
            .await?;
        let ids = rows.iter().map(|p| p.id).collect::<Vec<_>>();
        Self::create_base_units(&mut tx, &ids).await?;
        tx.commit().await?;
        Ok(rows)
    }

    /// Update product
    pub async fn update(
        pool: &PgPool,
        id: i64,
        args: ProductUpdateArgs<'_>,
    ) -> Result<Product, sqlx::Error> {
        let mut tx = pool.begin().await?;
        let previous: String =
            sqlx::query_scalar("SELECT base_unit FROM products WHERE id=$1 FOR UPDATE")
                .bind(id)
                .fetch_one(&mut *tx)
                .await?;
        let product=sqlx::query_as!(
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
                barcode = COALESCE($10, barcode),
                base_unit = COALESCE($11, base_unit),
                name_es = COALESCE($12, name_es),
                cost_price = CASE WHEN NOT EXISTS (SELECT 1 FROM inventory_records WHERE product_id = products.id) THEN COALESCE($13, cost_price) ELSE cost_price END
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
            args.barcode,
            args.base_unit,
            args.name_es,
            args.cost_price
        )
        .fetch_one(&mut *tx).await?;
        if product.base_unit != previous || args.barcode.is_some() {
            sqlx::query(
                "UPDATE product_units SET unit_name=$1,barcode=$2
                WHERE product_id=$3 AND unit_name=$4 AND conversion_factor=1",
            )
            .bind(&product.base_unit)
            .bind(&product.barcode)
            .bind(id)
            .bind(previous)
            .execute(&mut *tx)
            .await?;
        }
        tx.commit().await?;
        Ok(product)
    }
}

// Implement soft delete methods using macro
impl_soft_delete!(ProductRepository, "products");
