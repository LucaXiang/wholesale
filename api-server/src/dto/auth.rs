use serde::{Deserialize, Serialize};

/// Login request DTO
#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

/// User info in response (without sensitive data)
#[derive(Debug, Serialize)]
pub struct UserInfo {
    pub id: i64,
    pub username: String,
    pub permissions: Vec<String>,
}

/// Login response DTO
#[derive(Debug, Serialize)]
pub struct LoginResponse {
    pub token: String,
    pub user: UserInfo,
    pub expires_at: i64,
}

/// JWT Claims
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub jti: uuid::Uuid,
    pub sub: i64, // user_id
    pub username: String,
    pub permissions: Vec<String>,
    pub exp: i64, // Expiration time (Unix timestamp)
    pub iat: i64, // Issued at (Unix timestamp)
}

impl Claims {
    /// Check if user has a specific permission
    ///
    /// Supports three types of checks:
    /// 1. Superuser (`*`): If user has `*` permission, returns true
    /// 2. Exact match: If user has exact permission (e.g., `products:read`), returns true
    /// 3. Resource wildcard (`resource:*`): If required is `products:read` and user has `products:*`, returns true
    pub fn has_permission(&self, required: &str) -> bool {
        permits(&self.permissions, required)
    }
}

pub fn permits(grants: &[String], required: &str) -> bool {
    grants.iter().any(|grant| {
        grant == "*"
            || grant == required
            || required
                .split_once(':')
                .is_some_and(|(resource, _)| grant.strip_suffix(":*") == Some(resource))
    })
}
