use crate::db::models::Category;
use crate::db::repositories::SearchableRepository;
use crate::impl_soft_delete;
use sqlx::{PgPool, QueryBuilder};

pub struct CategoryCreateArgs<'a> {
    pub name: &'a str,
    pub description: Option<&'a str>,
}

pub struct CategoryUpdateArgs<'a> {
    pub name: Option<&'a str>,
    pub description: Option<&'a str>,
    pub is_active: Option<bool>,
}

pub struct CategoryRepository;

// Implement SearchableRepository trait for common search/filter logic
impl SearchableRepository for CategoryRepository {
    type Model = Category;

    fn table_name() -> &'static str {
        "categories"
    }

    fn searchable_columns() -> &'static [&'static str] {
        &["name", "description"]
    }
}

impl CategoryRepository {
    /// Get all active categories
    pub async fn find_all(pool: &PgPool) -> Result<Vec<Category>, sqlx::Error> {
        sqlx::query_as!(
            Category,
            "SELECT * FROM categories WHERE is_active = true ORDER BY created_at DESC"
        )
        .fetch_all(pool)
        .await
    }

    // find_with_filter is now provided by SearchableRepository trait

    /// Get category by ID
    pub async fn find_by_id(pool: &PgPool, id: i64) -> Result<Option<Category>, sqlx::Error> {
        sqlx::query_as!(Category, "SELECT * FROM categories WHERE id = $1", id)
            .fetch_optional(pool)
            .await
    }

    /// Create new category
    pub async fn create(
        pool: &PgPool,
        args: CategoryCreateArgs<'_>,
    ) -> Result<Category, sqlx::Error> {
        sqlx::query_as!(
            Category,
            r#"
            INSERT INTO categories (name, description)
            VALUES ($1, $2)
            RETURNING *
            "#,
            args.name,
            args.description
        )
        .fetch_one(pool)
        .await
    }

    /// Update category (using COALESCE for partial updates)
    pub async fn update(
        pool: &PgPool,
        id: i64,
        args: CategoryUpdateArgs<'_>,
    ) -> Result<Category, sqlx::Error> {
        sqlx::query_as!(
            Category,
            r#"
            UPDATE categories
            SET name = COALESCE($2, name),
                description = COALESCE($3, description),
                is_active = COALESCE($4, is_active),
                updated_at = NOW()
            WHERE id = $1
            RETURNING *
            "#,
            id,
            args.name,
            args.description,
            args.is_active
        )
        .fetch_one(pool)
        .await
    }

    /// Bulk create categories
    pub async fn create_bulk(
        pool: &PgPool,
        categories: Vec<CategoryCreateArgs<'_>>,
    ) -> Result<Vec<Category>, sqlx::Error> {
        let mut query_builder: QueryBuilder<sqlx::Postgres> = QueryBuilder::new(
            "INSERT INTO categories (name, description) "
        );

        query_builder.push_values(categories, |mut b, category| {
            b.push_bind(category.name)
                .push_bind(category.description);
        });

        query_builder.push(" RETURNING *");

        query_builder
            .build_query_as::<Category>()
            .fetch_all(pool)
            .await
    }
}

// Implement soft delete methods using macro
impl_soft_delete!(CategoryRepository, "categories");
