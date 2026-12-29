use crate::db::models::Customer;
use crate::db::repositories::SearchableRepository;
use crate::impl_soft_delete;
use sqlx::{PgPool, QueryBuilder};

pub struct CustomerCreateArgs<'a> {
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
    pub customer_group_id: Option<i64>,
}

pub struct CustomerUpdateArgs<'a> {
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
    pub customer_group_id: Option<i64>,
    pub is_active: Option<bool>,
}

pub struct CustomerRepository;

// Implement SearchableRepository trait for common search/filter logic
impl SearchableRepository for CustomerRepository {
    type Model = Customer;

    fn table_name() -> &'static str {
        "customers"
    }

    fn searchable_columns() -> &'static [&'static str] {
        &["name", "contact_person", "phone", "email", "nif"]
    }
}

impl CustomerRepository {
    /// Get all active customers
    pub async fn find_all(pool: &PgPool) -> Result<Vec<Customer>, sqlx::Error> {
        sqlx::query_as!(
            Customer,
            "SELECT * FROM customers WHERE is_active = true ORDER BY created_at DESC"
        )
        .fetch_all(pool)
        .await
    }

    // find_with_filter is now provided by SearchableRepository trait

    /// Get customer by ID
    pub async fn find_by_id(pool: &PgPool, id: i64) -> Result<Option<Customer>, sqlx::Error> {
        sqlx::query_as!(Customer, "SELECT * FROM customers WHERE id = $1", id)
            .fetch_optional(pool)
            .await
    }

    /// Create new customer
    pub async fn create(
        pool: &PgPool,
        args: CustomerCreateArgs<'_>,
    ) -> Result<Customer, sqlx::Error> {
        sqlx::query_as!(
            Customer,
            r#"
            INSERT INTO customers (name, contact_person, phone, email, address, nif, postal_code, city, province, country, customer_group_id)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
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
            args.country,
            args.customer_group_id
        )
        .fetch_one(pool)
        .await
    }

    /// Bulk create customers
    pub async fn create_bulk(
        pool: &PgPool,
        customers: Vec<CustomerCreateArgs<'_>>,
    ) -> Result<Vec<Customer>, sqlx::Error> {
        let mut query_builder: QueryBuilder<sqlx::Postgres> = QueryBuilder::new(
            "INSERT INTO customers (name, contact_person, phone, email, address, nif, postal_code, city, province, country, customer_group_id) ",
        );

        query_builder.push_values(customers, |mut b, customer| {
            b.push_bind(customer.name)
                .push_bind(customer.contact_person)
                .push_bind(customer.phone)
                .push_bind(customer.email)
                .push_bind(customer.address)
                .push_bind(customer.nif)
                .push_bind(customer.postal_code)
                .push_bind(customer.city)
                .push_bind(customer.province)
                .push_bind(customer.country)
                .push_bind(customer.customer_group_id);
        });

        query_builder.push(" RETURNING *");

        query_builder
            .build_query_as::<Customer>()
            .fetch_all(pool)
            .await
    }

    /// Update customer
    pub async fn update(
        pool: &PgPool,
        id: i64,
        args: CustomerUpdateArgs<'_>,
    ) -> Result<Customer, sqlx::Error> {
        sqlx::query_as!(
            Customer,
            r#"
            UPDATE customers
            SET name = COALESCE($2, name),
                contact_person = COALESCE($3, contact_person),
                phone = COALESCE($4, phone),
                email = COALESCE($5, email),
                address = COALESCE($6, address),
                nif = COALESCE($7, nif),
                postal_code = COALESCE($8, postal_code),
                city = COALESCE($9, city),
                province = COALESCE($10, province),
                country = COALESCE($11, country),
                customer_group_id = COALESCE($12, customer_group_id),
                is_active = COALESCE($13, is_active)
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
            args.country,
            args.customer_group_id,
            args.is_active
        )
        .fetch_one(pool)
        .await
    }
}

// Implement soft delete methods using macro
impl_soft_delete!(CustomerRepository, "customers");
