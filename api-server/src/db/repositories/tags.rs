use crate::db::models::{Tag, TagWithUsage};
use sqlx::PgPool;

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
            SELECT id, name, color, is_active, created_at, updated_at
            FROM tags
            WHERE is_active = true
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
                t.is_active,
                t.created_at,
                t.updated_at,
                COUNT(DISTINCT put.product_unit_id) as "usage_count!"
            FROM tags t
            LEFT JOIN product_unit_tags put ON t.id = put.tag_id
            WHERE t.is_active = true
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
            SELECT id, name, color, is_active, created_at, updated_at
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
            SELECT id, name, color, is_active, created_at, updated_at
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
            RETURNING id, name, color, is_active, created_at, updated_at
            "#,
            args.name,
            args.color
        )
        .fetch_one(pool)
        .await
    }

    /// Update tag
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
            RETURNING id, name, color, is_active, created_at, updated_at
            "#,
            id,
            args.name,
            args.color,
            args.is_active
        )
        .fetch_one(pool)
        .await
    }

    /// Delete tag (soft delete)
    pub async fn delete(pool: &PgPool, id: i64) -> Result<(), sqlx::Error> {
        sqlx::query!("UPDATE tags SET is_active = false WHERE id = $1", id)
            .execute(pool)
            .await?;
        Ok(())
    }
}
