use crate::db::models::User;
use crate::dto::{Claims, LoginResponse, UserInfo};
use bcrypt::{DEFAULT_COST, hash, verify};
use chrono::Utc;
use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation, decode, encode};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AuthError {
    #[error("Invalid credentials")]
    InvalidCredentials,

    #[error("Token generation failed: {0}")]
    TokenGenerationFailed(String),

    #[error("Token validation failed: {0}")]
    TokenValidationFailed(String),

    #[error("Password hashing failed: {0}")]
    HashingFailed(String),
}

pub struct AuthService {
    jwt_secret: String,
    jwt_expiration: i64,
}

impl AuthService {
    pub fn new(jwt_secret: String, jwt_expiration: i64) -> Self {
        Self {
            jwt_secret,
            jwt_expiration,
        }
    }

    /// Verify password against hash
    pub fn verify_password(&self, password: &str, hash: &str) -> Result<bool, AuthError> {
        verify(password, hash).map_err(|e| AuthError::HashingFailed(e.to_string()))
    }

    /// Hash password
    pub fn hash_password(&self, password: &str) -> Result<String, AuthError> {
        hash(password, DEFAULT_COST).map_err(|e| AuthError::HashingFailed(e.to_string()))
    }

    /// Generate JWT token for user
    pub fn generate_token(&self, user: &User, jti: uuid::Uuid) -> Result<LoginResponse, AuthError> {
        let now = Utc::now().timestamp();
        let exp = now + self.jwt_expiration;

        let claims = Claims {
            jti,
            sub: user.id,
            username: user.username.clone(),
            permissions: user.get_permissions(),
            exp,
            iat: now,
        };

        let token = encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(self.jwt_secret.as_bytes())
                .map_err(|e| AuthError::TokenGenerationFailed(e.to_string()))?,
        )
        .map_err(|e| AuthError::TokenGenerationFailed(e.to_string()))?;

        Ok(LoginResponse {
            token,
            user: UserInfo {
                id: user.id,
                username: user.username.clone(),
                permissions: user.get_permissions(),
            },
            expires_at: exp,
        })
    }

    /// Validate JWT token and extract claims
    pub fn validate_token(&self, token: &str) -> Result<Claims, AuthError> {
        decode::<Claims>(
            token,
            &DecodingKey::from_secret(self.jwt_secret.as_bytes())
                .map_err(|e| AuthError::TokenValidationFailed(e.to_string()))?,
            &Validation::default(),
        )
        .map(|data| data.claims)
        .map_err(|e| AuthError::TokenValidationFailed(e.to_string()))
    }

    /// Authenticate user and generate token
    pub fn authenticate(
        &self,
        user: &User,
        password: &str,
        jti: uuid::Uuid,
    ) -> Result<LoginResponse, AuthError> {
        if !self.verify_password(password, &user.password_hash)? {
            return Err(AuthError::InvalidCredentials);
        }

        self.generate_token(user, jti)
    }
}
