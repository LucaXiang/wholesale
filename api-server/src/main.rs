use api_server::{ApiServer, config::Config};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load environment variables from .env file
    dotenvy::dotenv().ok();

    // Load configuration
    let config = Config::from_env()?;

    // Start server
    let server = ApiServer::start_with_fallback(config, false).await?;

    // Wait for Ctrl+C
    tokio::signal::ctrl_c().await?;

    // Shutdown server
    server.shutdown().await;

    Ok(())
}
