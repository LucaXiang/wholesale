use crate::db::models::User;
use serde::{Deserialize, Serialize};

/// Create user request
#[derive(Debug, Deserialize)]
pub struct CreateUserRequest {
    pub username: String,
    pub password: String,
    pub permissions: Option<Vec<String>>,
    pub customer_group_id: Option<i64>,
}

/// Update user request
#[derive(Debug, Deserialize)]
pub struct UpdateUserRequest {
    pub password: Option<String>,
    pub permissions: Option<Vec<String>>,
    pub customer_group_id: Option<i64>,
}

/// Bulk delete users request
#[derive(Debug, Deserialize)]
pub struct DeleteUsersRequest {
    pub ids: Vec<i64>,
}

/// User response (excludes sensitive data)
#[derive(Debug, Serialize)]
pub struct UserResponse {
    pub id: i64,
    pub username: String,
    pub permissions: Vec<String>,
    pub customer_group_id: Option<i64>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

impl From<User> for UserResponse {
    fn from(user: User) -> Self {
        let permissions = user.get_permissions();
        Self {
            id: user.id,
            username: user.username,
            permissions,
            customer_group_id: user.customer_group_id,
            created_at: user.created_at,
            updated_at: user.updated_at,
        }
    }
}
