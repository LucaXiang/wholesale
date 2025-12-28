use crate::db::models::{Tag, TagWithUsage};
use crate::impl_soft_delete;
use sqlx::{PgPool, QueryBuilder};

pub struct TagCreateArgs<'a> {
    pub name: &'a str,
    pub color: &'a str,
}

pub struct TagUpdateArgs<'a> {
    pub name: Option<&'a str>,
    pub color: Option<&'a str>,
    pub is_active: Option<bool>,
}

pub struct TagRepository;

impl TagRepository {
    /// Get all active tags
    pub async fn find_all(pool: &PgPool) -> Result<Vec<Tag>, sqlx::Error> {
        sqlx::query_as!(
            Tag,
            r#"
            SELECT id, name, color, is_system, is_active, created_at, updated_at
            FROM tags
            ORDER BY name ASC
            "#
        )
        .fetch_all(pool)
        .await
    }

    /// Get all tags with usage count
    pub async fn find_all_with_usage(pool: &PgPool) -> Result<Vec<TagWithUsage>, sqlx::Error> {
        sqlx::query_as!(
            TagWithUsage,
            r#"
            SELECT
                t.id,
                t.name,
                t.color,
                t.is_system,
                t.is_active,
                t.created_at,
                t.updated_at,
                COUNT(DISTINCT put.product_unit_id) as "usage_count!"
            FROM tags t
            LEFT JOIN product_unit_tags put ON t.id = put.tag_id
            GROUP BY t.id
            ORDER BY t.name ASC
            "#
        )
        .fetch_all(pool)
        .await
    }

    /// Get tag by ID
    pub async fn find_by_id(pool: &PgPool, id: i64) -> Result<Option<Tag>, sqlx::Error> {
        sqlx::query_as!(
            Tag,
            r#"
            SELECT id, name, color, is_system, is_active, created_at, updated_at
            FROM tags
            WHERE id = $1
            "#,
            id
        )
        .fetch_optional(pool)
        .await
    }

    /// Get tag by name
    pub async fn find_by_name(pool: &PgPool, name: &str) -> Result<Option<Tag>, sqlx::Error> {
        sqlx::query_as!(
            Tag,
            r#"
            SELECT id, name, color, is_system, is_active, created_at, updated_at
            FROM tags
            WHERE name = $1
            "#,
            name
        )
        .fetch_optional(pool)
        .await
    }

    /// Create new tag
    pub async fn create(pool: &PgPool, args: TagCreateArgs<'_>) -> Result<Tag, sqlx::Error> {
        sqlx::query_as!(
            Tag,
            r#"
            INSERT INTO tags (name, color)
            VALUES ($1, $2)
            RETURNING id, name, color, is_system, is_active, created_at, updated_at
            "#,
            args.name,
            args.color
        )
        .fetch_one(pool)
        .await
    }

    /// Update tag (cannot update system tags)
    pub async fn update(
        pool: &PgPool,
        id: i64,
        args: TagUpdateArgs<'_>,
    ) -> Result<Tag, sqlx::Error> {
        sqlx::query_as!(
            Tag,
            r#"
            UPDATE tags
            SET
                name = COALESCE($2, name),
                color = COALESCE($3, color),
                is_active = COALESCE($4, is_active),
                updated_at = NOW()
            WHERE id = $1
            RETURNING id, name, color, is_system, is_active, created_at, updated_at
            "#,
            id,
            args.name,
            args.color,
            args.is_active
        )
        .fetch_one(pool)
        .await
    }

    /// Bulk create tags
    pub async fn create_bulk(
        pool: &PgPool,
        tags: Vec<TagCreateArgs<'_>>,
    ) -> Result<Vec<Tag>, sqlx::Error> {
        let mut query_builder: QueryBuilder<sqlx::Postgres> = QueryBuilder::new(
            "INSERT INTO tags (name, color) "
        );

        query_builder.push_values(tags, |mut b, tag| {
            b.push_bind(tag.name)
                .push_bind(tag.color);
        });

        query_builder.push(" RETURNING *");

        query_builder
            .build_query_as::<Tag>()
            .fetch_all(pool)
            .await
    }

}

// Implement hard delete methods using macro
impl_soft_delete!(TagRepository, "tags");
