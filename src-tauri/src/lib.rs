use api_server::{config::Config, ApiServer};
use std::sync::Arc;
use tauri::Manager;
use tokio::sync::Mutex;

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

/// Get the API server base URL
#[tauri::command]
async fn get_api_url(app_handle: tauri::AppHandle) -> Result<String, String> {
    // Try to get the server from app state
    if let Some(server_mutex) = app_handle.try_state::<Arc<Mutex<Option<ApiServer>>>>() {
        let server_guard = server_mutex.lock().await;
        if let Some(server) = server_guard.as_ref() {
            return Ok(format!("http://127.0.0.1:{}/api", server.port));
        }
    }

    // Fallback: check environment variable
    if let Ok(url) = std::env::var("API_URL") {
        return Ok(url);
    }

    // Default fallback
    Ok("http://127.0.0.1:3000/api".to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let handle = app.handle().clone();

            // Spawn async setup task
            tauri::async_runtime::spawn(async move {
                // Get database URL from environment or use default
                let database_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| {
                    "postgresql://crab_user:crab_password@localhost:5432/crab_wholesale".to_string()
                });

                let jwt_secret = std::env::var("JWT_SECRET")
                    .unwrap_or_else(|_| "dev-secret-change-in-production".to_string());

                let config = Config::embedded(database_url, jwt_secret);

                match ApiServer::start(config).await {
                    Ok(server) => {
                        tracing::info!("API server started successfully on port {}", server.port);
                        // Store server in app state for shutdown
                        handle.manage(Arc::new(Mutex::new(Some(server))));
                    }
                    Err(e) => {
                        tracing::error!("Failed to start API server: {}", e);
                        // Consider showing error dialog to user
                        eprintln!("FATAL: API server failed to start: {}", e);
                    }
                }
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![greet, get_api_url])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
