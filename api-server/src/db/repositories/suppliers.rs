use crate::db::models::Supplier;
use crate::db::repositories::SearchableRepository;
use crate::impl_soft_delete;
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

// Implement SearchableRepository trait for common search/filter logic
impl SearchableRepository for SupplierRepository {
    type Model = Supplier;

    fn table_name() -> &'static str {
        "suppliers"
    }

    fn searchable_columns() -> &'static [&'static str] {
        &["name", "contact_person", "phone", "email", "nif"]
    }
}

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

    // find_with_filter is now provided by SearchableRepository trait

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

}

// Implement soft delete methods using macro
impl_soft_delete!(SupplierRepository, "suppliers");
