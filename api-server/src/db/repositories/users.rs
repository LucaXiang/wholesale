use crate::db::models::User;
use crate::db::repositories::traits::SearchableRepository;
use sqlx::PgPool;

/// User repository for database operations
pub struct UserRepository;

impl SearchableRepository for UserRepository {
    type Model = User;

    fn table_name() -> &'static str {
        "users"
    }

    fn searchable_columns() -> &'static [&'static str] {
        &["username"]
    }
}

impl UserRepository {
    /// Find user by username
    pub async fn find_by_username(
        pool: &PgPool,
        username: &str,
    ) -> Result<Option<User>, sqlx::Error> {
        sqlx::query_as::<_, User>(
            "SELECT id, username, password_hash, permissions, created_at, updated_at
             FROM users
             WHERE username = $1 AND is_active",
        )
        .bind(username)
        .fetch_optional(pool)
        .await
    }

    /// Find user by ID
    pub async fn find_by_id(pool: &PgPool, id: i64) -> Result<Option<User>, sqlx::Error> {
        sqlx::query_as::<_, User>(
            "SELECT id, username, password_hash, permissions, created_at, updated_at
             FROM users
             WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(pool)
        .await
    }

    /// Create a new user
    pub async fn create(
        pool: &PgPool,
        username: &str,
        password_hash: &str,
        permissions: &serde_json::Value,
    ) -> Result<User, sqlx::Error> {
        sqlx::query_as::<_, User>(
            "INSERT INTO users (username, password_hash, permissions)
             VALUES ($1, $2, $3)
             RETURNING id, username, password_hash, permissions, created_at, updated_at",
        )
        .bind(username)
        .bind(password_hash)
        .bind(permissions)
        .fetch_one(pool)
        .await
    }

    pub async fn update(
        pool: &PgPool,
        id: i64,
        password_hash: Option<String>,
        permissions: Option<serde_json::Value>,
    ) -> Result<User, sqlx::Error> {
        sqlx::query_as::<_, User>(
            "UPDATE users SET password_hash=COALESCE($2,password_hash),
            permissions=COALESCE($3,permissions), updated_at=NOW() WHERE id=$1 AND is_active
            RETURNING id,username,password_hash,permissions,created_at,updated_at",
        )
        .bind(id)
        .bind(password_hash)
        .bind(permissions)
        .fetch_one(pool)
        .await
    }

    /// Delete user
    pub async fn delete(pool: &PgPool, id: i64) -> Result<(), sqlx::Error> {
        let result = sqlx::query("DELETE FROM users WHERE id = $1")
            .bind(id)
            .execute(pool)
            .await?;

        if result.rows_affected() == 0 {
            return Err(sqlx::Error::RowNotFound);
        }

        Ok(())
    }
}
