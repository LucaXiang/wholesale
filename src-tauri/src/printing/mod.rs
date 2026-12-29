mod receipt;
mod system;
use crate::ServerState;
use api_server::{
    api::{AppState, middleware::auth::authenticate, routes::retail},
    dto::Claims,
};
use serde::{Deserialize, Serialize};
use std::{
    net::{Ipv4Addr, SocketAddrV4},
    path::{Path, PathBuf},
    time::Duration,
};
use tauri::{Manager, State};
use tokio::{io::AsyncWriteExt, net::TcpStream, sync::Mutex, time::timeout};

static JOB: Mutex<()> = Mutex::const_new(());
const TIMEOUT: Duration = Duration::from_secs(6);

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
#[serde(rename_all = "snake_case", tag = "kind", deny_unknown_fields)]
enum Connection {
    Off,
    Network { ip: Ipv4Addr, port: u16 },
    System { queue: String },
}
#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
#[serde(rename_all = "snake_case")]
enum Graphics {
    Raster,
    Epson,
}
#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct Printer {
    connection: Connection,
    dots: u16,
    cut: bool,
    auto: bool,
    store: String,
    graphics: Graphics,
}
impl Default for Printer {
    fn default() -> Self {
        Self {
            connection: Connection::Off,
            dots: 576,
            cut: false,
            auto: false,
            store: "螃蟹零售".into(),
            graphics: Graphics::Raster,
        }
    }
}
impl Printer {
    fn validate(&self) -> Result<(), String> {
        if self.store.trim().is_empty()
            || self.store.chars().count() > 40
            || self.store.chars().any(char::is_control)
        {
            return Err("店名需为 1 至 40 个可见字符".into());
        }
        if !matches!(self.dots, 384 | 512 | 576) {
            return Err("请选择有效打印宽度".into());
        }
        match &self.connection {
            Connection::Network { ip, port } if !ip.is_private() || *port < 1024 => {
                Err("请使用门店局域网 IPv4 地址和 1024 至 65535 的打印端口".into())
            }
            Connection::System { queue } if queue.trim().is_empty() || queue.contains('\0') => {
                Err("请选择本机打印队列".into())
            }
            Connection::Off if self.auto => Err("请先配置打印机".into()),
            _ => Ok(()),
        }
    }
}
fn file(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    app.path()
        .app_config_dir()
        .map(|p| p.join("receipt.json"))
        .map_err(|_| "无法读取本机配置目录".into())
}
fn read(path: &Path) -> Result<Printer, String> {
    let data = match std::fs::read(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Printer::default()),
        Err(_) => return Err("无法打开小票机设置".into()),
        Ok(data) => data,
    };
    let config: Printer =
        serde_json::from_slice(&data).map_err(|_| "小票机设置损坏，请重新配置")?;
    config.validate()?;
    Ok(config)
}
fn save(path: &Path, config: &Printer) -> Result<(), String> {
    use std::io::Write;
    config.validate()?;
    let directory = path.parent().ok_or("无效设置目录")?;
    std::fs::create_dir_all(directory).map_err(|_| "无法创建设置目录")?;
    let mut tmp = tempfile::NamedTempFile::new_in(directory).map_err(|_| "无法创建临时文件")?;
    let json = serde_json::to_vec(config).map_err(|_| "配置格式无效")?;
    tmp.write_all(&json)
        .and_then(|_| tmp.as_file().sync_all())
        .map_err(|_| "无法写入设置")?;
    tmp.persist(path).map_err(|_| "无法保存小票机设置")?;
    Ok(())
}
async fn authorized(
    state: &ServerState,
    token: &str,
    permission: &str,
) -> Result<(AppState, Claims), String> {
    let state = state
        .borrow()
        .as_ref()
        .and_then(|v| v.as_ref().ok())
        .map(|s| s.state.clone())
        .ok_or("本机服务未就绪")?;
    let claims = authenticate(&state, token)
        .await
        .map_err(|_| "请重新登录")?;
    if !claims.has_permission(permission) {
        return Err("没有此操作的权限".into());
    }
    Ok((state, claims))
}
async fn queues() -> Result<Vec<String>, String> {
    timeout(TIMEOUT, tokio::task::spawn_blocking(system::queues))
        .await
        .map_err(|_| "读取队列超时")?
        .map_err(|_| "无法读取打印队列")?
}

#[tauri::command]
pub async fn printer_settings(
    app: tauri::AppHandle,
    state: State<'_, ServerState>,
    token: String,
) -> Result<Printer, String> {
    authorized(&state, &token, "settings:read").await?;
    read(&file(&app)?)
}
#[tauri::command]
pub async fn list_printers(
    state: State<'_, ServerState>,
    token: String,
) -> Result<Vec<String>, String> {
    authorized(&state, &token, "settings:read").await?;
    queues().await
}
#[tauri::command]
pub async fn save_printer(
    app: tauri::AppHandle,
    state: State<'_, ServerState>,
    token: String,
    config: Printer,
) -> Result<(), String> {
    authorized(&state, &token, "settings:update").await?;
    config.validate()?;
    if let Connection::System { ref queue } = config.connection
        && !queues().await?.contains(queue)
    {
        return Err("该打印队列已移除".into());
    }
    save(&file(&app)?, &config)
}
async fn network(addr: SocketAddrV4, payload: Option<&[u8]>) -> Result<String, String> {
    let mut stream = timeout(Duration::from_secs(3), TcpStream::connect(addr))
        .await
        .map_err(|_| "连接超时，请检查打印机网络")?
        .map_err(|_| "无法连接，请检查 IP、端口和电源")?;
    let Some(bytes) = payload else {
        return Ok("端口可连接，请打印测试页确认纸张".into());
    };
    timeout(TIMEOUT, async {
        stream.write_all(bytes).await?;
        stream.shutdown().await
    })
    .await
    .ok()
    .and_then(Result::ok)
    .ok_or("发送中断，可能已部分出纸，请核对后再补打")?;
    Ok("小票已发送，请确认出纸".into())
}
async fn dispatch(config: Printer, rows: Option<Vec<receipt::Row>>) -> Result<String, String> {
    config.validate()?;
    let guard = JOB.try_lock().map_err(|_| "小票机正在工作，请稍后补打")?;
    let bytes = if let Some(rows) = rows {
        let settings = config.clone();
        Some(
            tokio::task::spawn_blocking(move || receipt::encode(&settings, rows))
                .await
                .map_err(|_| "小票排版失败")??,
        )
    } else {
        None
    };
    match config.connection {
        Connection::Off => Err("请在系统设置中连接小票机".into()),
        Connection::Network { ip, port } => {
            network(SocketAddrV4::new(ip, port), bytes.as_deref()).await
        }
        Connection::System { queue } => {
            if !queues().await?.contains(&queue) {
                return Err("未找到打印队列，请核对系统打印机设置".into());
            }
            let Some(data) = bytes else {
                return Ok("已找到本机队列，请打印测试页确认出纸".into());
            };
            // Retain the lock if the spooler does not return by the deadline.
            timeout(
                TIMEOUT,
                tokio::task::spawn_blocking(move || {
                    let _guard = guard;
                    system::dispatch(&queue, &data)
                }),
            )
            .await
            .map_err(|_| "等待队列超时，请核对是否出纸")?
            .map_err(|_| "打印进程异常，请核对是否出纸")??;
            Ok("已提交打印队列，请确认出纸".into())
        }
    }
}
#[tauri::command]
pub async fn test_printer(
    state: State<'_, ServerState>,
    token: String,
    config: Printer,
    print: bool,
) -> Result<String, String> {
    authorized(&state, &token, "settings:update").await?;
    let rows = print.then(|| receipt::document(&config.store, None, false));
    dispatch(config, rows).await
}
#[tauri::command]
pub async fn print_sale(
    app: tauri::AppHandle,
    state: State<'_, ServerState>,
    token: String,
    id: i64,
    automatic: bool,
    copy: bool,
) -> Result<Option<String>, String> {
    let (db, claims) = authorized(&state, &token, "sales:print").await?;
    let config = read(&file(&app)?)?;
    if automatic && !config.auto {
        return Ok(None);
    }
    if config.connection == Connection::Off {
        return Err("请先在系统设置中连接小票机".into());
    }
    let Some(job) = retail::begin_print(&db.pool, &claims, id, automatic, copy)
        .await
        .map_err(|_| "无法登记打印，请检查权限和单号")?
    else {
        return Ok(Some("本单已有打印记录，请先确认是否出纸".into()));
    };
    let rows = receipt::document(&config.store, Some(&job.sale), job.copy);
    let result = dispatch(config, Some(rows)).await;
    job.finish(&db.pool, result.is_ok())
        .await
        .map_err(|_| "未能更新打印状态，请核对是否出纸")?;
    result.map(Some)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn simulated_printer_receives_whole_document_and_probe_is_silent() {
        use tokio::{io::AsyncReadExt, net::TcpListener};
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = SocketAddrV4::new(Ipv4Addr::LOCALHOST, listener.local_addr().unwrap().port());
        let config = Printer::default();
        let job = receipt::encode(&config, receipt::document("收银测试", None, false)).unwrap();
        for payload in [None, Some(job.as_slice())] {
            let read = async {
                let (mut socket, _) = listener.accept().await.unwrap();
                let mut buf = vec![];
                socket.read_to_end(&mut buf).await.unwrap();
                buf
            };
            let (status, bytes) = tokio::join!(network(addr, payload), read);
            status.unwrap();
            assert_eq!(bytes, payload.unwrap_or_default());
        }
        drop(listener);
        assert!(network(addr, Some(&job)).await.is_err());
    }
    #[test]
    fn printer_config_is_validated_and_persisted() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("printer.json");
        assert_eq!(read(&path).unwrap(), Printer::default());
        let mut settings = Printer {
            connection: Connection::Network {
                ip: Ipv4Addr::new(192, 168, 1, 7),
                port: 9100,
            },
            auto: true,
            ..Printer::default()
        };
        save(&path, &settings).unwrap();
        assert_eq!(read(&path).unwrap(), settings);
        settings.dots = 0;
        assert!(save(&path, &settings).is_err());
        settings.dots = 384;
        settings.connection = Connection::Network {
            ip: Ipv4Addr::LOCALHOST,
            port: 9100,
        };
        assert!(save(&path, &settings).is_err());
        assert!(read(&path).unwrap().auto);
    }
}
