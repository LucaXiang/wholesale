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
    pub sub: i64,  // user_id
    pub username: String,
    pub permissions: Vec<String>,
    pub exp: i64,  // Expiration time (Unix timestamp)
    pub iat: i64,  // Issued at (Unix timestamp)
}

impl Claims {
    /// Check if user has a specific permission
    pub fn has_permission(&self, permission: &str) -> bool {
        self.permissions.contains(&"*".to_string()) || self.permissions.contains(&permission.to_string())
    }
}
