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
    ///
    /// Supports three types of checks:
    /// 1. Superuser (`*`): If user has `*` permission, returns true
    /// 2. Exact match: If user has exact permission (e.g., `products:read`), returns true
    /// 3. Resource wildcard (`resource:*`): If required is `products:read` and user has `products:*`, returns true
    pub fn has_permission(&self, required: &str) -> bool {
        // 1. Superuser check
        if self.permissions.contains(&"*".to_string()) {
            return true;
        }

        // 2. Exact match
        if self.permissions.contains(&required.to_string()) {
            return true;
        }

        // 3. Resource wildcard check
        // If required is "products:read" or just "products", check if user has "products:*"
        if let Some(colon_pos) = required.find(':') {
            // Required format: "resource:action" -> check for "resource:*"
            let resource = &required[..colon_pos];
            let resource_wildcard = format!("{}:*", resource);
            if self.permissions.contains(&resource_wildcard) {
                return true;
            }
        } else {
            // Required format: "resource" -> check for "resource:*"
            let resource_wildcard = format!("{}:*", required);
            if self.permissions.contains(&resource_wildcard) {
                return true;
            }
        }

        false
    }
}
