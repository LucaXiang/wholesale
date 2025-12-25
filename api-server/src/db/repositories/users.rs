use crate::db::models::User;
use sqlx::PgPool;

/// User repository for database operations
pub struct UserRepository;

impl UserRepository {
    /// Find user by username
    pub async fn find_by_username(pool: &PgPool, username: &str) -> Result<Option<User>, sqlx::Error> {
        sqlx::query_as::<_, User>(
            "SELECT id, username, password_hash, permissions, created_at, updated_at
             FROM users
             WHERE username = $1"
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
             WHERE id = $1"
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
             RETURNING id, username, password_hash, permissions, created_at, updated_at"
        )
        .bind(username)
        .bind(password_hash)
        .bind(permissions)
        .fetch_one(pool)
        .await
    }

    /// Update user permissions
    pub async fn update_permissions(
        pool: &PgPool,
        id: i64,
        permissions: &serde_json::Value,
    ) -> Result<User, sqlx::Error> {
        sqlx::query_as::<_, User>(
            "UPDATE users
             SET permissions = $1, updated_at = NOW()
             WHERE id = $2
             RETURNING id, username, password_hash, permissions, created_at, updated_at"
        )
        .bind(permissions)
        .bind(id)
        .fetch_one(pool)
        .await
    }

    /// Update user password
    pub async fn update_password(
        pool: &PgPool,
        id: i64,
        password_hash: &str,
    ) -> Result<User, sqlx::Error> {
        sqlx::query_as::<_, User>(
            "UPDATE users
             SET password_hash = $1, updated_at = NOW()
             WHERE id = $2
             RETURNING id, username, password_hash, permissions, created_at, updated_at"
        )
        .bind(password_hash)
        .bind(id)
        .fetch_one(pool)
        .await
    }
}
