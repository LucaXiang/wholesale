use crate::db::models::Category;
use sqlx::PgPool;

pub struct CategoryCreateArgs<'a> {
    pub name: &'a str,
    pub description: Option<&'a str>,
    pub is_active: Option<bool>,
}

pub struct CategoryUpdateArgs<'a> {
    pub name: Option<&'a str>,
    pub description: Option<&'a str>,
    pub is_active: Option<bool>,
}

pub async fn create(pool: &PgPool, args: CategoryCreateArgs<'_>) -> Result<Category, sqlx::Error> {
    let is_active = args.is_active.unwrap_or(true);
    sqlx::query_as!(
        Category,
        r#"
        INSERT INTO categories (name, description, is_active)
        VALUES ($1, $2, $3)
        RETURNING *
        "#,
        args.name,
        args.description,
        is_active
    )
    .fetch_one(pool)
    .await
}

pub async fn get_by_id(pool: &PgPool, id: i64) -> Result<Option<Category>, sqlx::Error> {
    sqlx::query_as!(
        Category,
        r#"
        SELECT * FROM categories WHERE id = $1
        "#,
        id
    )
    .fetch_optional(pool)
    .await
}

pub async fn get_all(pool: &PgPool) -> Result<Vec<Category>, sqlx::Error> {
    sqlx::query_as!(
        Category,
        r#"
        SELECT * FROM categories ORDER BY id ASC
        "#
    )
    .fetch_all(pool)
    .await
}

pub async fn get_active(pool: &PgPool) -> Result<Vec<Category>, sqlx::Error> {
    sqlx::query_as!(
        Category,
        r#"
        SELECT * FROM categories WHERE is_active = true ORDER BY id ASC
        "#
    )
    .fetch_all(pool)
    .await
}

pub async fn update(
    pool: &PgPool,
    id: i64,
    args: CategoryUpdateArgs<'_>,
) -> Result<Option<Category>, sqlx::Error> {
    let mut builder = sqlx::QueryBuilder::new("UPDATE categories SET ");
    let mut separated = builder.separated(", ");

    if let Some(name) = args.name {
        separated.push("name = ");
        separated.push_bind_unseparated(name);
    }

    if let Some(description) = args.description {
        separated.push("description = ");
        separated.push_bind_unseparated(description);
    }

    if let Some(is_active) = args.is_active {
        separated.push("is_active = ");
        separated.push_bind_unseparated(is_active);
    }

    builder.push(" WHERE id = ");
    builder.push_bind(id);
    builder.push(" RETURNING *");

    builder
        .build_query_as::<Category>()
        .fetch_optional(pool)
        .await
}

pub async fn delete(pool: &PgPool, id: i64) -> Result<bool, sqlx::Error> {
    // Soft delete by setting is_active = false, or hard delete?
    // Usually categories might be linked, so soft delete is safer.
    // However, if we want real delete:
    let result = sqlx::query!(
        r#"
        DELETE FROM categories WHERE id = $1
        "#,
        id
    )
    .execute(pool)
    .await?;

    Ok(result.rows_affected() > 0)
}
