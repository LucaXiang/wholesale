# 基础设施功能文档

> 本文保留早期架构和开发背景。当前命令、数据库结构与认证约定请以[项目说明](../README.md)、[升级说明](UPGRADE.md)及 [API 文档](../api-server/README.md)为准。

本文档描述项目的基础设施增强功能，包括日志、错误处理、配置管理、性能监控和开发工具。

## 目录

1. [日志系统](#日志系统)
2. [错误处理](#错误处理)
3. [配置管理](#配置管理)
4. [性能监控](#性能监控)
5. [开发工具](#开发工具)

---

## 日志系统

### 后端日志 (Rust)

基于 `tracing` 和 `tracing-subscriber` 的结构化日志系统。

#### 配置

通过环境变量控制：

```bash
# 日志格式
LOG_JSON=false          # true: JSON 格式（生产环境）, false: 美化格式（开发环境）

# 日志级别
RUST_LOG=info,api_server=debug,sqlx=warn,tower_http=debug
```

#### 日志级别

- `error` - 错误信息（服务器错误、数据库连接失败等）
- `warn` - 警告信息（4xx 错误、端口冲突等）
- `info` - 一般信息（服务器启动、请求完成等）
- `debug` - 调试信息（请求详情、SQL 查询等）
- `trace` - 详细追踪（内部函数调用等）

#### 日志特性

**请求日志中间件** (`api-server/src/api/middleware/logging.rs`):
- 自动记录所有 HTTP 请求
- 包含请求方法、URI、状态码、耗时
- 自动添加请求 ID (`x-request-id`)
- 提取客户端 IP (支持 `x-forwarded-for`, `x-real-ip`)
- 根据状态码自动调整日志级别（4xx=warn, 5xx=error）

**示例日志输出**:

```
2025-01-15T10:23:45.123Z INFO api_server::lib: Starting API server...
2025-01-15T10:23:45.234Z INFO api_server::config: Configuration loaded:
2025-01-15T10:23:45.234Z INFO api_server::config:   Server: 127.0.0.1:3000
2025-01-15T10:23:45.345Z INFO api_server::db: Database connection pool created successfully
2025-01-15T10:23:46.123Z INFO request{request_id="a1b2c3d4"}: api_server::api::middleware::logging: Request completed method=POST uri=/api/auth/login route=/api/auth/login status=200 duration_ms=45 client_ip=127.0.0.1
```

### 前端日志 (TypeScript)

结构化日志系统 (`src/lib/utils/logger.ts`)。

#### 使用方法

```typescript
import { logger } from '$lib/utils/logger';

// 不同级别的日志
logger.debug('调试信息', { userId: 123 });
logger.info('用户登录', { username: 'admin' });
logger.warn('警告信息', { detail: 'something' });
logger.error('错误发生', new Error('Failed'), { context: 'login' });

// 导出日志
const logs = logger.exportLogs();

// 清空日志
logger.clearLogs();
```

#### 配置

```bash
# .env.local
VITE_LOG_LEVEL=INFO  # DEBUG, INFO, WARN, ERROR
```

#### 浏览器控制台访问

```javascript
// 在浏览器控制台
__logger.setLevel('DEBUG');
__logger.getRecentLogs(50);
__logger.exportLogs();
```

---

## 错误处理

### 后端错误处理 (Rust)

完整的错误类型系统 (`api-server/src/api/error.rs`)。

#### 错误类型

```rust
pub enum ApiError {
    DatabaseError(sqlx::Error),           // 数据库错误
    AuthError(AuthError),                 // 认证错误
    AuthenticationError(String),          // 认证失败
    AuthorizationError(String),           // 权限不足
    Unauthorized,                         // 未授权
    Forbidden(String),                    // 禁止访问
    NotFound(String),                     // 资源不存在
    BadRequest(String),                   // 请求错误
    Conflict(String),                     // 冲突（如重复创建）
    ValidationError(String),              // 验证错误
    InternalError(String),                // 内部错误
    ServiceUnavailable(String),           // 服务不可用
    JwtError(jsonwebtoken::errors::Error),// JWT 错误
    BcryptError(BcryptError),             // 密码哈希错误
}
```

#### 错误响应格式

```json
{
  "error": {
    "code": "AUTHENTICATION_ERROR",
    "message": "Invalid credentials",
    "status": 401
  }
}
```

#### 数据库错误映射

自动将 PostgreSQL 错误码映射到 HTTP 状态码：

- `23505` (唯一约束违反) → `409 CONFLICT`
- `23503` (外键约束违反) → `400 BAD_REQUEST`
- `23514` (检查约束违反) → `400 BAD_REQUEST`

#### 自动日志记录

错误会根据严重程度自动记录：
- `DatabaseError`, `InternalError`, `ServiceUnavailable` → `error` 级别
- 其他错误 → `warn` 级别

### 前端错误处理 (TypeScript)

全局错误边界 (`src/lib/utils/error-boundary.ts`)。

#### 功能

- **自动捕获未处理的错误** - `window.error` 事件
- **自动捕获未处理的 Promise 拒绝** - `unhandledrejection` 事件
- **错误去重** - 2 秒内相同错误只显示一次
- **智能错误消息** - 根据错误类型显示用户友好的中文提示
- **错误记录** - 所有错误记录到 logger

#### 使用方法

```typescript
import { errorBoundary } from '$lib/utils/error-boundary';

// 手动捕获错误
try {
  // 可能出错的代码
} catch (error) {
  errorBoundary.captureError(error, { context: 'user-action' });
}

// 包装异步函数
const safeFunction = errorBoundary.wrap(async () => {
  // 异步操作
}, { context: 'background-task' });
```

---

## 配置管理

### 后端配置 (Rust)

完整的配置验证系统 (`api-server/src/config.rs`)。

#### 配置项

```rust
pub struct Config {
    pub database_url: String,          // 数据库连接 URL
    pub server_host: String,           // 服务器监听地址
    pub server_port: u16,              // 服务器监听端口
    pub jwt_secret: String,            // JWT 密钥
    pub jwt_expiration: i64,           // JWT 过期时间（秒）
    pub log_json: bool,                // JSON 格式日志
    pub log_level: String,             // 日志级别
    pub cors_allowed_origins: Option<String>, // CORS 允许的来源
    pub max_db_connections: u32,       // 最大数据库连接数
}
```

#### 配置验证

启动时自动验证：

- JWT 密钥长度 ≥ 32 字符
- 服务器端口 ≥ 1024（避免需要 root 权限）
- 数据库 URL 格式正确（`postgres://` 或 `postgresql://`）
- JWT 过期时间 > 0
- 数据库连接数 ≥ 1

#### 敏感信息脱敏

配置日志自动脱敏敏感信息：

```
Configuration loaded:
  Server: 127.0.0.1:3000
  Database: postgresql://***:***@localhost:5432/crab_wholesale
  JWT Secret: *** (64 chars)
  JWT Expiration: 3153600000s
  Log JSON: false
  Max DB Connections: 10
```

### 前端配置

通过环境变量配置：

```bash
# .env.local
VITE_API_URL=http://localhost:3000/api  # API 地址（仅浏览器模式）
VITE_LOG_LEVEL=INFO                      # 日志级别
```

---

## 性能监控

### 请求性能监控

**请求耗时追踪** - 所有 HTTP 请求自动记录耗时：

```
INFO Request completed method=POST uri=/api/auth/login status=200 duration_ms=45
```

### 数据库连接池监控

**连接池配置** (`api-server/src/db/mod.rs`):

```rust
PgPoolOptions::new()
    .max_connections(max_connections)    // 最大连接数
    .acquire_timeout(Duration::from_secs(10))  // 获取连接超时
    .idle_timeout(Duration::from_secs(600))    // 空闲连接超时 (10 分钟)
    .max_lifetime(Duration::from_secs(1800))   // 连接最大生命周期 (30 分钟)
```

**日志输出**:

```
INFO Creating database connection pool (max: 10)
INFO Database connection pool created successfully
```

### 监控指标

可通过日志查看：

- 请求响应时间（`duration_ms`）
- 请求状态码分布
- 错误率（warn/error 日志）
- 数据库连接池状态

---

## 开发工具

### DevTools 面板 (仅开发模式)

**功能** (`src/lib/components/DevTools.svelte`):

- **日志查看器** - 查看、刷新、清空、导出前端日志
- **认证信息** - 查看登录状态、权限、Token
- **性能信息** - 查看内存使用、环境变量
- **快捷键** - `Ctrl+Shift+D` / `Cmd+Shift+D` 打开/关闭

**界面**:

![DevTools](./docs/devtools.png)

**浏览器控制台访问**:

```javascript
// 调试工具
__logger        // 日志系统
__errorBoundary // 错误边界

// 示例
__logger.getRecentLogs(100);
__logger.setLevel('DEBUG');
__errorBoundary.captureError(new Error('Test'));
```

---

## 最佳实践

### 日志记录

✅ **推荐**:
```rust
tracing::info!("User logged in", user_id = user.id, username = %user.username);
```

❌ **不推荐**:
```rust
println!("User {} logged in", user.username);
```

### 错误处理

✅ **推荐**:
```rust
let user = UserRepository::find_by_id(&pool, id)
    .await?
    .ok_or_else(|| ApiError::NotFound("User not found".to_string()))?;
```

❌ **不推荐**:
```rust
let user = UserRepository::find_by_id(&pool, id)
    .await
    .unwrap()
    .unwrap();
```

### 配置管理

✅ **推荐**:
```bash
# 在本机生成随机值，另存到受保护的环境配置
export JWT_SECRET="$(openssl rand -hex 32)"
```

❌ **不推荐**:
```rust
let jwt_secret = "secret123"; // 硬编码
```

### 性能监控

定期检查日志：

```bash
# 查找慢请求 (> 1000ms)
grep "duration_ms" logs/*.log | awk '$NF > 1000'

# 查看错误率
grep -c "ERROR" logs/*.log
grep -c "WARN" logs/*.log
```

---

## 生产环境配置

### 后端

```bash
# .env
LOG_JSON=true
RUST_LOG=info,api_server=info,sqlx=error
MAX_DB_CONNECTIONS=20
```

### 前端

```bash
# .env.production
VITE_LOG_LEVEL=WARN
```

### 日志收集

推荐使用日志收集服务（如 Loki, ELK Stack）收集 JSON 格式日志：

```bash
# 启用 JSON 日志
LOG_JSON=true cargo run
```

示例 JSON 日志：

```json
{
  "timestamp": "2025-01-15T10:23:45.123Z",
  "level": "INFO",
  "target": "api_server::api::middleware::logging",
  "fields": {
    "message": "Request completed",
    "method": "POST",
    "uri": "/api/auth/login",
    "status": 200,
    "duration_ms": 45,
    "client_ip": "127.0.0.1"
  },
  "span": {
    "request_id": "a1b2c3d4"
  }
}
```

---

## 故障排查

### 后端日志级别调整

```bash
# 临时启用详细日志
RUST_LOG=debug cargo run

# 仅调试特定模块
RUST_LOG=api_server::api::routes=trace cargo run
```

### 前端调试

```javascript
// 浏览器控制台
__logger.setLevel('DEBUG');
__logger.getRecentLogs();
```

### 常见问题

**Q: 日志文件太大？**
A: 使用日志轮转工具（如 `logrotate`）或减少日志级别。

**Q: 如何追踪特定请求？**
A: 查看响应头中的 `x-request-id`，在日志中搜索该 ID。

**Q: 性能问题排查？**
A: 查看 `duration_ms` 字段，找出慢请求。

---

## 相关文件

- `api-server/src/logger.rs` - 后端日志配置
- `api-server/src/api/middleware/logging.rs` - 请求日志中间件
- `api-server/src/api/error.rs` - 错误类型定义
- `api-server/src/config.rs` - 配置管理
- `api-server/src/db/mod.rs` - 数据库连接池
- `src/lib/utils/logger.ts` - 前端日志系统
- `src/lib/utils/error-boundary.ts` - 前端错误边界
- `src/lib/components/DevTools.svelte` - 开发工具面板
- `api-server/.env.example` - 后端环境变量示例
- `.env.local.example` - 前端环境变量示例

---

## 更新历史

- **2025-01-15**: 初始版本 - 完整的基础设施增强
  - 结构化日志系统（后端 + 前端）
  - 完善的错误处理和错误链
  - 配置验证和管理
  - 请求性能监控中间件
  - 数据库连接池监控
  - 开发工具面板
