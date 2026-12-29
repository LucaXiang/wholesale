use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;
use thiserror::Error;

/// API error types with detailed context
#[derive(Debug, Error)]
pub enum ApiError {
    #[error("Database error: {0}")]
    DatabaseError(#[from] sqlx::Error),

    #[error("Authentication error: {0}")]
    AuthError(#[from] crate::services::AuthError),

    #[error("Authentication failed: {0}")]
    AuthenticationError(String),

    #[error("Authorization failed: {0}")]
    AuthorizationError(String),

    #[error("Unauthorized")]
    Unauthorized,

    #[error("Forbidden: {0}")]
    Forbidden(String),

    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Bad request: {0}")]
    BadRequest(String),

    #[error("Conflict: {0}")]
    Conflict(String),

    #[error("Validation error: {0}")]
    ValidationError(String),

    #[error("Internal server error: {0}")]
    InternalError(String),

    #[error("Service unavailable: {0}")]
    ServiceUnavailable(String),

    #[error("JWT error: {0}")]
    JwtError(#[from] jsonwebtoken::errors::Error),

    #[error("Password hashing error: {0}")]
    BcryptError(#[from] bcrypt::BcryptError),
}

impl ApiError {
    /// Get the HTTP status code for this error
    pub fn status_code(&self) -> StatusCode {
        match self {
            Self::DatabaseError(sqlx_error) => {
                // Map specific database errors to appropriate status codes
                match sqlx_error {
                    sqlx::Error::RowNotFound => StatusCode::NOT_FOUND,
                    sqlx::Error::Database(db_err) => {
                        // Check for constraint violations, etc.
                        if let Some(code) = db_err.code() {
                            match code.as_ref() {
                                "23505" => StatusCode::CONFLICT,    // Unique violation
                                "23503" => StatusCode::BAD_REQUEST, // Foreign key violation
                                "22003" | "22001" | "23514" => StatusCode::BAD_REQUEST, // Check violation
                                _ => StatusCode::INTERNAL_SERVER_ERROR,
                            }
                        } else {
                            StatusCode::INTERNAL_SERVER_ERROR
                        }
                    }
                    _ => StatusCode::INTERNAL_SERVER_ERROR,
                }
            }
            Self::AuthError(_) => StatusCode::UNAUTHORIZED,
            Self::AuthenticationError(_) => StatusCode::UNAUTHORIZED,
            Self::AuthorizationError(_) => StatusCode::FORBIDDEN,
            Self::Unauthorized => StatusCode::UNAUTHORIZED,
            Self::Forbidden(_) => StatusCode::FORBIDDEN,
            Self::NotFound(_) => StatusCode::NOT_FOUND,
            Self::BadRequest(_) => StatusCode::BAD_REQUEST,
            Self::Conflict(_) => StatusCode::CONFLICT,
            Self::ValidationError(_) => StatusCode::UNPROCESSABLE_ENTITY,
            Self::InternalError(_) => StatusCode::INTERNAL_SERVER_ERROR,
            Self::ServiceUnavailable(_) => StatusCode::SERVICE_UNAVAILABLE,
            Self::JwtError(_) => StatusCode::UNAUTHORIZED,
            Self::BcryptError(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    /// Get error code for client-side error handling
    pub fn error_code(&self) -> &str {
        match self {
            Self::DatabaseError(_) => "DATABASE_ERROR",
            Self::AuthError(_) => "AUTH_ERROR",
            Self::AuthenticationError(_) => "AUTHENTICATION_ERROR",
            Self::AuthorizationError(_) => "AUTHORIZATION_ERROR",
            Self::Unauthorized => "UNAUTHORIZED",
            Self::Forbidden(_) => "FORBIDDEN",
            Self::NotFound(_) => "NOT_FOUND",
            Self::BadRequest(_) => "BAD_REQUEST",
            Self::Conflict(_) => "CONFLICT",
            Self::ValidationError(_) => "VALIDATION_ERROR",
            Self::InternalError(_) => "INTERNAL_ERROR",
            Self::ServiceUnavailable(_) => "SERVICE_UNAVAILABLE",
            Self::JwtError(_) => "JWT_ERROR",
            Self::BcryptError(_) => "BCRYPT_ERROR",
        }
    }

    /// Check if this error should be logged as an error (vs warning)
    pub fn should_log_as_error(&self) -> bool {
        matches!(
            self,
            Self::DatabaseError(_) | Self::InternalError(_) | Self::ServiceUnavailable(_)
        )
    }
}

/// Convert ApiError into an HTTP response
impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = self.status_code();
        let error_code = self.error_code();
        let message = match &self {
            Self::DatabaseError(sqlx::Error::Database(e))
                if e.constraint() == Some("booked_movement") =>
            {
                "销售流水不可直接修改，请在销售记录办理退货".into()
            }
            Self::DatabaseError(sqlx::Error::Database(e))
                if e.constraint() == Some("inventory_balance") =>
            {
                "库存不足，请核对出入库数量".into()
            }
            Self::DatabaseError(sqlx::Error::Database(e))
                if e.constraint() == Some("inventory_unit") =>
            {
                "所选单位不可用，请重新选择商品单位".into()
            }
            Self::DatabaseError(_) if status == StatusCode::CONFLICT => {
                "记录已存在，请检查重复字段".into()
            }
            Self::DatabaseError(_) if status == StatusCode::BAD_REQUEST => {
                "数据不符合约束，请检查数量、金额与关联记录".into()
            }
            Self::DatabaseError(sqlx::Error::RowNotFound) => "未找到记录".into(),
            Self::AuthenticationError(_)
            | Self::AuthError(crate::services::AuthError::InvalidCredentials) => {
                "账号或密码错误".into()
            }
            _ if status == StatusCode::UNAUTHORIZED => "登录已失效，请重新登录".into(),
            _ if status.is_server_error() => "服务暂时不可用，请稍后重试".into(),
            _ => self.to_string(),
        };

        // Log the error with appropriate level
        if self.should_log_as_error() {
            tracing::error!(
                error = ?self,
                status = status.as_u16(),
                error_code = error_code,
                "Request failed with error"
            );
        } else {
            tracing::warn!(
                error = ?self,
                status = status.as_u16(),
                error_code = error_code,
                "Request failed with warning"
            );
        }

        // Return JSON error response
        let body = Json(json!({
            "error": {
                "code": error_code,
                "message": message,
                "status": status.as_u16(),
            }
        }));

        (status, body).into_response()
    }
}

/// Helper trait to convert Results to ApiError
pub trait IntoApiError<T> {
    fn into_api_error(self) -> Result<T, ApiError>;
}

impl<T, E: Into<ApiError>> IntoApiError<T> for Result<T, E> {
    fn into_api_error(self) -> Result<T, ApiError> {
        self.map_err(|e| e.into())
    }
}
