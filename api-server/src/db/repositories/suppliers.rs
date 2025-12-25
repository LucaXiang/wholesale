use crate::db::models::Supplier;
use sqlx::{PgPool, QueryBuilder};

pub struct SupplierCreateArgs<'a> {
    pub name: &'a str,
    pub contact_person: Option<&'a str>,
    pub phone: Option<&'a str>,
    pub email: Option<&'a str>,
    pub address: Option<&'a str>,
    pub nif: Option<&'a str>,
    pub postal_code: Option<&'a str>,
    pub city: Option<&'a str>,
    pub province: Option<&'a str>,
    pub country: Option<&'a str>,
}

pub struct SupplierUpdateArgs<'a> {
    pub name: Option<&'a str>,
    pub contact_person: Option<&'a str>,
    pub phone: Option<&'a str>,
    pub email: Option<&'a str>,
    pub address: Option<&'a str>,
    pub nif: Option<&'a str>,
    pub postal_code: Option<&'a str>,
    pub city: Option<&'a str>,
    pub province: Option<&'a str>,
    pub country: Option<&'a str>,
}

pub struct SupplierRepository;

impl SupplierRepository {
    /// Get all active suppliers
    pub async fn find_all(pool: &PgPool) -> Result<Vec<Supplier>, sqlx::Error> {
        sqlx::query_as!(
            Supplier,
            "SELECT * FROM suppliers WHERE is_active = true ORDER BY created_at DESC"
        )
        .fetch_all(pool)
        .await
    }

    /// Get suppliers with filters
    pub async fn find_with_filter(
        pool: &PgPool,
        page: i64,
        page_size: i64,
        search: Option<String>,
        search_key: Option<String>,
    ) -> Result<(Vec<Supplier>, i64), sqlx::Error> {
        let mut query_builder: QueryBuilder<sqlx::Postgres> =
            QueryBuilder::new("SELECT * FROM suppliers WHERE is_active = true");
        let mut count_builder: QueryBuilder<sqlx::Postgres> =
            QueryBuilder::new("SELECT COUNT(*) FROM suppliers WHERE is_active = true");

        if let Some(s) = search {
            if !s.is_empty() {
                let key = search_key.unwrap_or_else(|| "all".to_string());

                if key == "all" {
                    let term = format!("%{}%", s);

                    query_builder.push(" AND (name ILIKE ");
                    query_builder.push_bind(term.clone());
                    query_builder.push(" OR contact_person ILIKE ");
                    query_builder.push_bind(term.clone());
                    query_builder.push(" OR phone ILIKE ");
                    query_builder.push_bind(term.clone());
                    query_builder.push(" OR email ILIKE ");
                    query_builder.push_bind(term.clone());
                    query_builder.push(" OR nif ILIKE ");
                    query_builder.push_bind(term.clone());
                    query_builder.push(")");

                    count_builder.push(" AND (name ILIKE ");
                    count_builder.push_bind(term.clone());
                    count_builder.push(" OR contact_person ILIKE ");
                    count_builder.push_bind(term.clone());
                    count_builder.push(" OR phone ILIKE ");
                    count_builder.push_bind(term.clone());
                    count_builder.push(" OR email ILIKE ");
                    count_builder.push_bind(term.clone());
                    count_builder.push(" OR nif ILIKE ");
                    count_builder.push_bind(term); // Last one can move
                    count_builder.push(")");
                } else {
                    let allowed_cols = [
                        "name",
                        "contact_person",
                        "phone",
                        "email",
                        "nif",
                        "address",
                        "city",
                        "province",
                        "country",
                    ];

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

        let suppliers = query_builder
            .build_query_as::<Supplier>()
            .fetch_all(pool)
            .await?;

        Ok((suppliers, count))
    }

    /// Get supplier by ID
    pub async fn find_by_id(pool: &PgPool, id: i64) -> Result<Option<Supplier>, sqlx::Error> {
        sqlx::query_as!(Supplier, "SELECT * FROM suppliers WHERE id = $1", id)
            .fetch_optional(pool)
            .await
    }

    /// Create new supplier
    pub async fn create(
        pool: &PgPool,
        args: SupplierCreateArgs<'_>,
    ) -> Result<Supplier, sqlx::Error> {
        sqlx::query_as!(
            Supplier,
            r#"
            INSERT INTO suppliers (name, contact_person, phone, email, address, nif, postal_code, city, province, country)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
            RETURNING *
            "#,
            args.name,
            args.contact_person,
            args.phone,
            args.email,
            args.address,
            args.nif,
            args.postal_code,
            args.city,
            args.province,
            args.country
        )
        .fetch_one(pool)
        .await
    }

    /// Bulk create suppliers
    pub async fn create_bulk(
        pool: &PgPool,
        suppliers: Vec<SupplierCreateArgs<'_>>,
    ) -> Result<Vec<Supplier>, sqlx::Error> {
        let mut query_builder: QueryBuilder<sqlx::Postgres> = QueryBuilder::new(
            "INSERT INTO suppliers (name, contact_person, phone, email, address, nif, postal_code, city, province, country) "
        );

        query_builder.push_values(suppliers, |mut b, supplier| {
            b.push_bind(supplier.name)
                .push_bind(supplier.contact_person)
                .push_bind(supplier.phone)
                .push_bind(supplier.email)
                .push_bind(supplier.address)
                .push_bind(supplier.nif)
                .push_bind(supplier.postal_code)
                .push_bind(supplier.city)
                .push_bind(supplier.province)
                .push_bind(supplier.country);
        });

        query_builder.push(" RETURNING *");

        query_builder
            .build_query_as::<Supplier>()
            .fetch_all(pool)
            .await
    }

    /// Update supplier
    pub async fn update(
        pool: &PgPool,
        id: i64,
        args: SupplierUpdateArgs<'_>,
    ) -> Result<Supplier, sqlx::Error> {
        sqlx::query_as!(
            Supplier,
            r#"
            UPDATE suppliers
            SET name = COALESCE($2, name),
                contact_person = COALESCE($3, contact_person),
                phone = COALESCE($4, phone),
                email = COALESCE($5, email),
                address = COALESCE($6, address),
                nif = COALESCE($7, nif),
                postal_code = COALESCE($8, postal_code),
                city = COALESCE($9, city),
                province = COALESCE($10, province),
                country = COALESCE($11, country)
            WHERE id = $1
            RETURNING *
            "#,
            id,
            args.name,
            args.contact_person,
            args.phone,
            args.email,
            args.address,
            args.nif,
            args.postal_code,
            args.city,
            args.province,
            args.country
        )
        .fetch_one(pool)
        .await
    }

    /// Delete supplier (soft delete)
    pub async fn delete(pool: &PgPool, id: i64) -> Result<(), sqlx::Error> {
        sqlx::query!("UPDATE suppliers SET is_active = false WHERE id = $1", id)
            .execute(pool)
            .await?;
        Ok(())
    }

    /// Bulk delete suppliers (soft delete)
    pub async fn delete_bulk(pool: &PgPool, ids: &[i64]) -> Result<(), sqlx::Error> {
        sqlx::query!(
            "UPDATE suppliers SET is_active = false WHERE id = ANY($1)",
            ids
        )
        .execute(pool)
        .await?;
        Ok(())
    }
}
