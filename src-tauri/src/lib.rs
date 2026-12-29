mod printing;
use api_server::{ApiServer, config::Config};
use tauri::Manager;
use tokio::sync::watch;

type ServerState = watch::Receiver<Option<Result<ApiServer, String>>>;

#[tauri::command]
async fn get_api_url(state: tauri::State<'_, ServerState>) -> Result<String, String> {
    let mut server = state.inner().clone();
    let ready = server
        .wait_for(Option::is_some)
        .await
        .map_err(|_| "本地服务启动已中断")?;
    match ready.as_ref() {
        Some(Ok(server)) => Ok(format!("http://127.0.0.1:{}/api", server.port)),
        Some(Err(message)) => Err(message.clone()),
        None => Err("本地服务尚未启动".into()),
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    #[cfg(debug_assertions)]
    dotenvy::dotenv().ok();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let (sender, receiver) = watch::channel(None);
            app.manage(receiver);
            tauri::async_runtime::spawn(async move {
                let result = async {
                    let mut config = Config::from_env()?;
                    config.server_host = "127.0.0.1".into();
                    let origins =
                        "tauri://localhost,http://tauri.localhost,https://tauri.localhost";
                    config.cors_allowed_origins = Some(if cfg!(debug_assertions) {
                        format!("{origins},http://localhost:1420,http://127.0.0.1:1420")
                    } else {
                        origins.to_owned()
                    });
                    ApiServer::start(config).await
                }
                .await
                .map_err(|error| {
                    tracing::error!(%error, "本地服务启动失败");
                    "本地服务启动失败，请检查数据库和登录配置".to_string()
                });
                sender.send_replace(Some(result));
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_api_url,
            printing::printer_settings,
            printing::list_printers,
            printing::save_printer,
            printing::test_printer,
            printing::print_sale
        ])
        .run(tauri::generate_context!())
        .expect("无法启动桌面应用");
}
