use std::env;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("Missing environment variable: {0}")]
    MissingEnvVar(String),

    #[error("Invalid value for {0}: {1}")]
    InvalidValue(String, String),

    #[error("Validation failed: {0}")]
    ValidationFailed(String),
}

#[derive(Clone, Debug)]
pub struct Config {
    pub database_url: String,
    pub server_host: String,
    pub server_port: u16,
    pub jwt_secret: String,
    pub jwt_expiration: i64,
    pub log_json: bool,
    pub log_level: String,
    pub cors_allowed_origins: Option<String>,
    pub max_db_connections: u32,
}

impl Config {
    /// Load configuration from environment variables with validation
    pub fn from_env() -> Result<Self, ConfigError> {
        let config = Self {
            database_url: env::var("DATABASE_URL")
                .map_err(|_| ConfigError::MissingEnvVar("DATABASE_URL".to_string()))?,
            server_host: env::var("SERVER_HOST").unwrap_or_else(|_| "127.0.0.1".to_string()),
            server_port: env::var("SERVER_PORT")
                .unwrap_or_else(|_| "3000".to_string())
                .parse::<u16>()
                .map_err(|e| ConfigError::InvalidValue("SERVER_PORT".to_string(), e.to_string()))?,
            jwt_secret: env::var("JWT_SECRET")
                .map_err(|_| ConfigError::MissingEnvVar("JWT_SECRET".to_string()))?,
            jwt_expiration: env::var("JWT_EXPIRATION")
                .unwrap_or_else(|_| "3153600000".to_string()) // Default to 100 years
                .parse::<i64>()
                .map_err(|e| {
                    ConfigError::InvalidValue("JWT_EXPIRATION".to_string(), e.to_string())
                })?,
            log_json: env::var("LOG_JSON")
                .unwrap_or_else(|_| "false".to_string())
                .parse::<bool>()
                .unwrap_or(false),
            log_level: env::var("RUST_LOG")
                .unwrap_or_else(|_| "info,api_server=debug,sqlx=warn".to_string()),
            cors_allowed_origins: env::var("CORS_ALLOWED_ORIGINS").ok(),
            max_db_connections: env::var("MAX_DB_CONNECTIONS")
                .unwrap_or_else(|_| "10".to_string())
                .parse::<u32>()
                .map_err(|e| {
                    ConfigError::InvalidValue("MAX_DB_CONNECTIONS".to_string(), e.to_string())
                })?,
        };

        config.validate()?;
        Ok(config)
    }

    /// Create embedded configuration for Tauri
    pub fn embedded(database_url: String, jwt_secret: String) -> Self {
        Self {
            database_url,
            server_host: "127.0.0.1".to_string(),
            server_port: 3000,
            jwt_secret,
            jwt_expiration: 3153600000, // 100 years
            log_json: false,             // Pretty logs for desktop app
            log_level: "info,api_server=debug,sqlx=warn".to_string(),
            cors_allowed_origins: None,
            max_db_connections: 5, // Lower for embedded use
        }
    }

    /// Validate configuration values
    fn validate(&self) -> Result<(), ConfigError> {
        // Validate JWT secret length
        if self.jwt_secret.len() < 32 {
            return Err(ConfigError::ValidationFailed(
                "JWT_SECRET must be at least 32 characters long".to_string(),
            ));
        }

        // Validate server port range
        if self.server_port < 1024 {
            return Err(ConfigError::ValidationFailed(
                "SERVER_PORT should be >= 1024 (ports < 1024 require root)".to_string(),
            ));
        }

        // Validate database URL format
        if !self.database_url.starts_with("postgres://")
            && !self.database_url.starts_with("postgresql://")
        {
            return Err(ConfigError::ValidationFailed(
                "DATABASE_URL must be a valid PostgreSQL connection string".to_string(),
            ));
        }

        // Validate JWT expiration
        if self.jwt_expiration <= 0 {
            return Err(ConfigError::ValidationFailed(
                "JWT_EXPIRATION must be positive".to_string(),
            ));
        }

        // Validate max DB connections
        if self.max_db_connections == 0 {
            return Err(ConfigError::ValidationFailed(
                "MAX_DB_CONNECTIONS must be at least 1".to_string(),
            ));
        }

        Ok(())
    }

    /// Print configuration (with secrets masked)
    pub fn log_config(&self) {
        tracing::info!("Configuration loaded:");
        tracing::info!("  Server: {}:{}", self.server_host, self.server_port);
        tracing::info!("  Database: {}", self.mask_db_url(&self.database_url));
        tracing::info!("  JWT Secret: *** ({} chars)", self.jwt_secret.len());
        tracing::info!("  JWT Expiration: {}s", self.jwt_expiration);
        tracing::info!("  Log JSON: {}", self.log_json);
        tracing::info!("  Log Level: {}", self.log_level);
        tracing::info!("  Max DB Connections: {}", self.max_db_connections);
        if let Some(origins) = &self.cors_allowed_origins {
            tracing::info!("  CORS Allowed Origins: {}", origins);
        }
    }

    /// Mask sensitive parts of database URL
    fn mask_db_url(&self, url: &str) -> String {
        if let Some(at_pos) = url.rfind('@') {
            if let Some(colon_pos) = url[..at_pos].rfind("://") {
                let scheme = &url[..colon_pos + 3];
                let host_and_rest = &url[at_pos..];
                return format!("{}***:***{}", scheme, host_and_rest);
            }
        }
        "***".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_db_url_masking() {
        let config = Config::embedded(
            "postgresql://user:password@localhost:5432/db".to_string(),
            "a".repeat(32),
        );
        let masked = config.mask_db_url(&config.database_url);
        assert_eq!(masked, "postgresql://***:***@localhost:5432/db");
    }

    #[test]
    fn test_validation_jwt_secret_too_short() {
        let config = Config::embedded("postgresql://localhost/db".to_string(), "short".to_string());
        let result = config.validate();
        assert!(result.is_err());
    }
}
