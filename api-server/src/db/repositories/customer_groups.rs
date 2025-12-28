use crate::db::models::CustomerGroup;
use crate::db::repositories::SearchableRepository;
use crate::impl_soft_delete;
use sqlx::{PgPool, QueryBuilder};

pub struct CustomerGroupCreateArgs<'a> {
    pub name: &'a str,
    pub description: Option<&'a str>,
    pub parent_group_id: Option<i64>,
    pub color: Option<&'a str>,
}

pub struct CustomerGroupUpdateArgs<'a> {
    pub name: Option<&'a str>,
    pub description: Option<&'a str>,
    pub parent_group_id: Option<Option<i64>>,  // Option<Option<>> allows unsetting
    pub color: Option<&'a str>,
    pub is_active: Option<bool>,
}

pub struct CustomerGroupRepository;

// Implement SearchableRepository trait
impl SearchableRepository for CustomerGroupRepository {
    type Model = CustomerGroup;

    fn table_name() -> &'static str {
        "customer_groups"
    }

    fn searchable_columns() -> &'static [&'static str] {
        &["name", "description"]
    }
}

impl CustomerGroupRepository {
    /// Get all active customer groups
    pub async fn find_all(pool: &PgPool) -> Result<Vec<CustomerGroup>, sqlx::Error> {
        sqlx::query_as!(
            CustomerGroup,
            "SELECT * FROM customer_groups WHERE is_active = true ORDER BY name ASC"
        )
        .fetch_all(pool)
        .await
    }

    /// Get all customer groups with hierarchy awareness
    /// Returns all groups, can be processed client-side to build tree
    pub async fn find_all_with_hierarchy(
        pool: &PgPool,
    ) -> Result<Vec<CustomerGroup>, sqlx::Error> {
        // Simpler approach: fetch all groups and let application handle hierarchy
        // Root groups first (NULL parent), then by parent_id
        sqlx::query_as!(
            CustomerGroup,
            r#"
            SELECT * FROM customer_groups
            WHERE is_active = true
            ORDER BY
                CASE WHEN parent_group_id IS NULL THEN 0 ELSE 1 END,
                parent_group_id NULLS FIRST,
                name ASC
            "#
        )
        .fetch_all(pool)
        .await
    }

    /// Get customer group by ID
    pub async fn find_by_id(
        pool: &PgPool,
        id: i64,
    ) -> Result<Option<CustomerGroup>, sqlx::Error> {
        sqlx::query_as!(
            CustomerGroup,
            "SELECT * FROM customer_groups WHERE id = $1",
            id
        )
        .fetch_optional(pool)
        .await
    }

    /// Get all ancestors of a customer group (from child to root)
    pub async fn find_ancestors(pool: &PgPool, id: i64) -> Result<Vec<CustomerGroup>, sqlx::Error> {
        sqlx::query_as!(
            CustomerGroup,
            r#"
            SELECT cg.*
            FROM get_customer_group_ancestors($1) AS ancestors
            INNER JOIN customer_groups cg ON cg.id = ancestors.id
            ORDER BY ancestors.level
            "#,
            id
        )
        .fetch_all(pool)
        .await
    }

    /// Get all descendants of a customer group (from parent to leaf)
    pub async fn find_descendants(
        pool: &PgPool,
        id: i64,
    ) -> Result<Vec<CustomerGroup>, sqlx::Error> {
        sqlx::query_as!(
            CustomerGroup,
            r#"
            SELECT cg.*
            FROM get_customer_group_descendants($1) AS descendants
            INNER JOIN customer_groups cg ON cg.id = descendants.id
            ORDER BY descendants.level
            "#,
            id
        )
        .fetch_all(pool)
        .await
    }

    /// Create new customer group
    pub async fn create(
        pool: &PgPool,
        args: CustomerGroupCreateArgs<'_>,
    ) -> Result<CustomerGroup, sqlx::Error> {
        sqlx::query_as!(
            CustomerGroup,
            r#"
            INSERT INTO customer_groups (name, description, parent_group_id, color)
            VALUES ($1, $2, $3, $4)
            RETURNING *
            "#,
            args.name,
            args.description,
            args.parent_group_id,
            args.color
        )
        .fetch_one(pool)
        .await
    }

    /// Update customer group (using COALESCE for partial updates)
    pub async fn update(
        pool: &PgPool,
        id: i64,
        args: CustomerGroupUpdateArgs<'_>,
    ) -> Result<CustomerGroup, sqlx::Error> {
        // Handle Option<Option<>> for parent_group_id
        let parent_group_id = args.parent_group_id.flatten();

        sqlx::query_as!(
            CustomerGroup,
            r#"
            UPDATE customer_groups
            SET
                name = COALESCE($1, name),
                description = COALESCE($2, description),
                parent_group_id = CASE WHEN $3::boolean THEN $4 ELSE parent_group_id END,
                color = COALESCE($5, color),
                is_active = COALESCE($6, is_active)
            WHERE id = $7
            RETURNING *
            "#,
            args.name,
            args.description,
            args.parent_group_id.is_some(), // Flag to indicate parent_group_id update
            parent_group_id,
            args.color,
            args.is_active,
            id
        )
        .fetch_one(pool)
        .await
    }

    /// Bulk create customer groups
    pub async fn create_bulk(
        pool: &PgPool,
        groups: Vec<CustomerGroupCreateArgs<'_>>,
    ) -> Result<Vec<CustomerGroup>, sqlx::Error> {
        let mut query_builder: QueryBuilder<sqlx::Postgres> = QueryBuilder::new(
            "INSERT INTO customer_groups (name, description, parent_group_id, color) "
        );

        query_builder.push_values(groups, |mut b, group| {
            b.push_bind(group.name)
                .push_bind(group.description)
                .push_bind(group.parent_group_id)
                .push_bind(group.color);
        });

        query_builder.push(" RETURNING *");

        query_builder
            .build_query_as::<CustomerGroup>()
            .fetch_all(pool)
            .await
    }
}

// Implement hard delete methods using macro
impl_soft_delete!(CustomerGroupRepository, "customer_groups");
