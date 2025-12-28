use crate::db::models::User;
use crate::db::repositories::traits::SearchableRepository;
use sqlx::{PgPool, Postgres, QueryBuilder};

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

    // Override default implementation because users table doesn't have is_active column
    async fn find_with_filter(
        pool: &PgPool,
        page: i64,
        page_size: i64,
        search: Option<String>,
        search_key: Option<String>,
        sort_by: Option<String>,
        sort_order: Option<i32>,
    ) -> Result<(Vec<Self::Model>, i64), sqlx::Error> {
        let table = Self::table_name();
        let columns = Self::searchable_columns();

        let mut query_builder: QueryBuilder<Postgres> =
            QueryBuilder::new(format!("SELECT * FROM {}", table));
        let mut count_builder: QueryBuilder<Postgres> =
            QueryBuilder::new(format!("SELECT COUNT(*) FROM {}", table));

        // Add WHERE clause if search is present
        // Since we don't have is_active, we start with TRUE if search is needed
        if let Some(s) = search {
            if !s.is_empty() {
                query_builder.push(" WHERE ");
                count_builder.push(" WHERE ");

                let key = search_key.unwrap_or_else(|| "all".to_string());

                if key == "all" {
                    // Multi-column search
                    Self::apply_multi_column_search(&mut query_builder, &s, columns);
                    Self::apply_multi_column_search(&mut count_builder, &s, columns);
                } else {
                    // Single column search
                    Self::apply_single_column_search(&mut query_builder, &s, &key, columns);
                    Self::apply_single_column_search(&mut count_builder, &s, &key, columns);
                }
            }
        }

        // Get total count
        let total: i64 = count_builder.build_query_scalar().fetch_one(pool).await?;

        // Add ordering
        if let Some(sort_by) = sort_by {
             // Basic SQL injection protection: only allow alphanumeric and underscore
             if sort_by.chars().all(|c| c.is_alphanumeric() || c == '_') {
                 query_builder.push(format!(" ORDER BY {} ", sort_by));
                 if sort_order.unwrap_or(1) == 1 {
                     query_builder.push(" ASC");
                 } else {
                     query_builder.push(" DESC");
                 }
             } else {
                 query_builder.push(" ORDER BY created_at DESC");
             }
        } else {
            query_builder.push(" ORDER BY created_at DESC");
        }

        if page > 0 && page_size > 0 {
            let offset = (page - 1) * page_size;
            query_builder.push(" LIMIT ");
            query_builder.push_bind(page_size);
            query_builder.push(" OFFSET ");
            query_builder.push_bind(offset);
        }

        let items = query_builder
            .build_query_as::<Self::Model>()
            .fetch_all(pool)
            .await?;

        Ok((items, total))
    }
}

impl UserRepository {
    /// Find user by username
    pub async fn find_by_username(
        pool: &PgPool,
        username: &str,
    ) -> Result<Option<User>, sqlx::Error> {
        sqlx::query_as::<_, User>(
            "SELECT id, username, password_hash, permissions, customer_group_id, created_at, updated_at
             FROM users
             WHERE username = $1",
        )
        .bind(username)
        .fetch_optional(pool)
        .await
    }

    /// Find user by ID
    pub async fn find_by_id(pool: &PgPool, id: i64) -> Result<Option<User>, sqlx::Error> {
        sqlx::query_as::<_, User>(
            "SELECT id, username, password_hash, permissions, customer_group_id, created_at, updated_at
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
        customer_group_id: Option<i64>,
    ) -> Result<User, sqlx::Error> {
        sqlx::query_as::<_, User>(
            "INSERT INTO users (username, password_hash, permissions, customer_group_id)
             VALUES ($1, $2, $3, $4)
             RETURNING id, username, password_hash, permissions, customer_group_id, created_at, updated_at",
        )
        .bind(username)
        .bind(password_hash)
        .bind(permissions)
        .bind(customer_group_id)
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
             RETURNING id, username, password_hash, permissions, customer_group_id, created_at, updated_at",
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
             RETURNING id, username, password_hash, permissions, customer_group_id, created_at, updated_at",
        )
        .bind(password_hash)
        .bind(id)
        .fetch_one(pool)
        .await
    }

    /// Update user customer group
    pub async fn update_customer_group(
        pool: &PgPool,
        id: i64,
        customer_group_id: Option<i64>,
    ) -> Result<User, sqlx::Error> {
        sqlx::query_as::<_, User>(
            "UPDATE users
             SET customer_group_id = $1, updated_at = NOW()
             WHERE id = $2
             RETURNING id, username, password_hash, permissions, customer_group_id, created_at, updated_at",
        )
        .bind(customer_group_id)
        .bind(id)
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
