# API Server

通用的认证和权限框架，基于 Rust + Axum + PostgreSQL + JWT。

## 特性

- ✅ JWT 认证系统
- ✅ RBAC 权限框架（通用，不预设业务权限）
- ✅ PostgreSQL + SQLx（编译时类型检查）
- ✅ RESTful API
- ✅ 独立可部署 / Tauri 嵌入两种模式
- ✅ CORS、日志、错误处理中间件

## 快速开始

### 1. 启动 PostgreSQL

```bash
docker-compose up -d
```

### 2. 配置环境变量

```bash
cp .env.example .env
# 编辑 .env 文件配置数据库连接等
```

### 3. 运行数据库迁移

```bash
cd api-server
DATABASE_URL=postgresql://crab_user:crab_password@localhost:5432/crab_wholesale sqlx migrate run
```

### 4. 启动服务器

#### 独立模式
```bash
cd api-server
cargo run
# API 运行在 http://localhost:3000
```

#### 嵌入模式（Tauri）
```bash
cd ..
pnpm tauri dev
```

## API 端点

### 认证

- `POST /api/auth/login` - 登录获取 JWT token
  ```json
  // Request
  {
    "username": "admin",
    "password": "admin123"
  }

  // Response
  {
    "token": "eyJhbG...",
    "user": {
      "id": 1,
      "username": "admin",
      "permissions": ["*"]
    },
    "expires_at": 1735123456
  }
  ```

- `GET /api/auth/me` - 获取当前用户信息（需要认证）
  ```
  Headers: Authorization: Bearer <token>
  ```

### 健康检查

- `GET /api/health` - 服务健康状态

## 数据库 Schema

### users 表

```sql
CREATE TABLE users (
    id BIGSERIAL PRIMARY KEY,
    username VARCHAR(50) NOT NULL UNIQUE,
    password_hash VARCHAR(255) NOT NULL,
    permissions JSONB NOT NULL DEFAULT '[]'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
```

**permissions 字段**：
- 通用权限数组，由应用层定义具体权限
- 例如：`["user:read", "order:write"]` 或 `["admin"]` 或 `["*"]`
- `"*"` 表示超级管理员

## 默认用户

- **用户名**: `admin`
- **密码**: `admin123`
- **权限**: `["*"]`（超级管理员）

## 项目结构

```
api-server/
├── src/
│   ├── api/              # API 层
│   │   ├── error.rs      # 错误处理
│   │   ├── middleware/   # 中间件
│   │   │   ├── auth.rs   # JWT 认证
│   │   │   └── cors.rs   # CORS
│   │   ├── routes/       # 路由处理
│   │   │   ├── auth.rs   # 认证端点
│   │   │   └── health.rs # 健康检查
│   │   └── mod.rs        # Router 配置
│   ├── db/               # 数据库层
│   │   ├── models.rs     # 数据模型
│   │   ├── repositories/ # 数据访问
│   │   └── mod.rs
│   ├── services/         # 业务逻辑层
│   │   ├── auth.rs       # 认证服务（JWT、bcrypt）
│   │   └── mod.rs
│   ├── dto/              # 数据传输对象
│   │   ├── auth.rs       # 认证相关 DTO
│   │   └── mod.rs
│   ├── config.rs         # 配置管理
│   ├── lib.rs            # Library 入口（嵌入模式）
│   └── main.rs           # 独立运行入口
└── migrations/           # SQLx 数据库迁移
    ├── 20250101000000_create_users.sql
    └── 20250102000000_seed_admin.sql
```

## 扩展指南

### 添加新的业务 API

1. 在 `src/api/routes/` 创建新的路由文件
2. 在 `src/db/models.rs` 添加数据模型
3. 在 `src/db/repositories/` 添加数据访问层
4. 在 `src/api/mod.rs` 中注册路由

### 权限验证

使用 `auth_middleware` 保护需要认证的路由：

```rust
let protected_routes = Router::new()
    .route("/protected", get(handler))
    .layer(axum_middleware::from_fn_with_state(
        auth_service.clone(),
        middleware::auth_middleware,
    ));
```

在处理函数中获取用户权限：

```rust
pub async fn handler(
    Extension(claims): Extension<Claims>,
) -> Result<Json<Response>, ApiError> {
    // claims.permissions 包含用户权限列表
    // claims.sub 是用户 ID
}
```

## 开发工具

### 数据库迁移

```bash
# 创建新迁移
sqlx migrate add migration_name

# 运行迁移
sqlx migrate run

# 回滚迁移
sqlx migrate revert
```

### 生成 SQLx 元数据（离线编译）

```bash
DATABASE_URL=postgresql://crab_user:crab_password@localhost:5432/crab_wholesale cargo sqlx prepare
```

## License

MIT
