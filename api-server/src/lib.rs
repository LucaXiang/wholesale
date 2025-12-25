pub mod api;
pub mod config;
pub mod db;
pub mod dto;
pub mod logger;
pub mod services;

use crate::config::Config;
use crate::services::AuthService;
use std::sync::Arc;
use thiserror::Error;
use tokio::task::JoinHandle;

#[derive(Debug, Error)]
pub enum ServerError {
    #[error("Configuration error: {0}")]
    ConfigError(#[from] config::ConfigError),

    #[error("Database error: {0}")]
    DatabaseError(#[from] sqlx::Error),

    #[error("Migration error: {0}")]
    MigrationError(#[from] sqlx::migrate::MigrateError),

    #[error("Port {0} is already in use")]
    PortInUse(u16),

    #[error("Failed to bind to any port in range {0}-{1}")]
    NoAvailablePort(u16, u16),

    #[error("Server error: {0}")]
    ServerError(String),
}

pub struct ServerHandle {
    shutdown_tx: tokio::sync::oneshot::Sender<()>,
    server_task: JoinHandle<()>,
}

pub struct ApiServer {
    handle: Option<ServerHandle>,
    /// The actual port the server is running on
    pub port: u16,
}

impl ApiServer {
    /// Start the API server with automatic port fallback
    /// If the configured port is in use, tries ports 3001-3010
    pub async fn start(config: Config) -> Result<Self, ServerError> {
        Self::start_with_fallback(config, true).await
    }

    /// Start the API server with optional port fallback
    pub async fn start_with_fallback(config: Config, auto_fallback: bool) -> Result<Self, ServerError> {
        // Initialize logging
        logger::init_logger(config.log_json);

        tracing::info!("Starting API server...");
        config.log_config();

        // Create database pool
        let pool = db::create_pool(&config.database_url, config.max_db_connections).await?;

        // Run migrations
        tracing::info!("Running database migrations...");
        db::run_migrations(&pool).await?;

        // Create auth service
        let auth_service = Arc::new(AuthService::new(
            config.jwt_secret.clone(),
            config.jwt_expiration,
        ));

        // Create router
        let app = api::create_router(pool, auth_service);

        // Create shutdown channel
        let (shutdown_tx, shutdown_rx) = tokio::sync::oneshot::channel();

        // Try to bind to the configured port, with fallback if enabled
        let (listener, actual_port) = if auto_fallback {
            Self::bind_with_fallback(&config.server_host, config.server_port, 10).await?
        } else {
            let addr = format!("{}:{}", config.server_host, config.server_port);
            match tokio::net::TcpListener::bind(&addr).await {
                Ok(listener) => (listener, config.server_port),
                Err(_) => return Err(ServerError::PortInUse(config.server_port)),
            }
        };

        tracing::info!("Server listening on {}:{}", config.server_host, actual_port);

        let server_task = tokio::spawn(async move {
            axum::serve(listener, app)
                .with_graceful_shutdown(async {
                    shutdown_rx.await.ok();
                })
                .await
                .expect("Server error");
        });

        Ok(Self {
            handle: Some(ServerHandle {
                shutdown_tx,
                server_task,
            }),
            port: actual_port,
        })
    }

    /// Try to bind to a port, with automatic fallback to next available ports
    async fn bind_with_fallback(
        host: &str,
        start_port: u16,
        max_attempts: u16,
    ) -> Result<(tokio::net::TcpListener, u16), ServerError> {
        for offset in 0..max_attempts {
            let port = start_port + offset;
            let addr = format!("{}:{}", host, port);

            match tokio::net::TcpListener::bind(&addr).await {
                Ok(listener) => {
                    if offset > 0 {
                        tracing::warn!(
                            "Port {} was in use, using port {} instead",
                            start_port,
                            port
                        );
                    }
                    return Ok((listener, port));
                }
                Err(e) => {
                    if offset == 0 {
                        tracing::debug!("Port {} is in use: {}", port, e);
                    }
                    continue;
                }
            }
        }

        Err(ServerError::NoAvailablePort(
            start_port,
            start_port + max_attempts - 1,
        ))
    }

    /// Shutdown the server gracefully
    pub async fn shutdown(mut self) {
        if let Some(handle) = self.handle.take() {
            tracing::info!("Shutting down server...");
            let _ = handle.shutdown_tx.send(());
            let _ = handle.server_task.await;
            tracing::info!("Server stopped");
        }
    }
}
