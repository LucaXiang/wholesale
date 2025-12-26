# API Server

通用的认证和权限框架，基于 Rust + Axum + PostgreSQL + JWT。

## 特性

- ✅ JWT 认证系统
- ✅ **统一 RBAC 权限框架**（`resource:action` 格式）
- ✅ **细粒度权限检查**（支持通配符 `resource:*`）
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
- 权限数组，使用 `resource:action` 格式
- **标准格式**: `["products:read", "categories:create", "suppliers:*"]`
- **通配符**: `resource:*` 表示该资源的所有操作
- **超级管理员**: `["*"]` 拥有所有权限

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

## 权限系统

### 权限格式标准

- **格式**: `resource:action` (如 `products:read`, `categories:create`)
- **标准操作**: `read`, `create`, `update`, `delete`
- **通配符**: `resource:*` 表示该资源的所有操作
- **超级管理员**: `*` 拥有所有权限

### 权限检查机制

支持**三层检查**（在 `Claims::has_permission()` 中实现）：

1. **超级管理员** - 检查是否有 `*` 权限
2. **精确匹配** - 检查是否有完全相同的权限字符串
3. **资源通配符** - 检查是否有 `resource:*` 权限

示例：
```rust
// 用户权限: ["products:*", "suppliers:read"]
claims.has_permission("products:read")   // ✅ true (通配符匹配)
claims.has_permission("products:create") // ✅ true (通配符匹配)
claims.has_permission("suppliers:read")  // ✅ true (精确匹配)
claims.has_permission("suppliers:create") // ❌ false
```

### 在路由中使用权限检查

#### 方法 1: 在处理函数中检查（推荐）

```rust
use crate::api::middleware::auth::check_permission;
use crate::dto::Claims;
use axum::Extension;

pub async fn list_products(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
) -> Result<Json<Vec<Product>>, ApiError> {
    // 检查权限，失败返回 403 Forbidden
    check_permission(&claims, "products:read")?;

    // 业务逻辑
    let products = ProductRepository::find_all(&pool).await?;
    Ok(Json(products))
}

pub async fn create_product(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Json(req): Json<CreateProductRequest>,
) -> Result<Json<Product>, ApiError> {
    check_permission(&claims, "products:create")?;

    // 创建逻辑
    let product = ProductRepository::create(&pool, req).await?;
    Ok(Json(product))
}
```

#### 方法 2: 使用 require_admin 中间件

仅用于管理员专用端点：

```rust
// 在 src/api/mod.rs 中
let admin_routes = Router::new()
    .route("/users", get(list_users).post(create_user))
    .layer(axum_middleware::from_fn(middleware::require_admin));
```

### 权限最佳实践

1. **标准命名**: 使用 `resource:action` 格式
2. **细粒度**: 为每个操作设置独立权限（read/create/update/delete）
3. **通配符**: 为管理员角色使用 `resource:*`
4. **处理器检查**: 在每个处理函数开头调用 `check_permission()`
5. **清晰错误**: 权限不足时返回明确的错误消息

## 扩展指南

### 添加新的业务 API

以添加 "orders" 资源为例：

#### 1. 创建数据库迁移
```bash
sqlx migrate add create_orders_table
```

#### 2. 添加 Model
```rust
// src/db/models.rs
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Order {
    pub id: i64,
    pub customer_id: i64,
    pub total: Decimal,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
```

#### 3. 创建 Repository
```rust
// src/db/repositories/orders.rs
pub struct OrderRepository;

impl OrderRepository {
    pub async fn find_all(pool: &PgPool) -> Result<Vec<Order>, sqlx::Error> {
        sqlx::query_as!(Order, "SELECT * FROM orders WHERE is_active = true")
            .fetch_all(pool)
            .await
    }
    // ... 其他 CRUD 方法
}
```

#### 4. 创建 DTOs
```rust
// src/dto/orders.rs
#[derive(Debug, Deserialize)]
pub struct CreateOrderRequest {
    pub customer_id: i64,
    pub total: Decimal,
}

#[derive(Debug, Serialize)]
pub struct OrderResponse {
    pub id: i64,
    pub customer_id: i64,
    pub total: Decimal,
}
```

#### 5. 实现 Routes（含权限检查）
```rust
// src/api/routes/orders.rs
use crate::api::middleware::auth::check_permission;

pub async fn list_orders(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
) -> Result<Json<Vec<OrderResponse>>, ApiError> {
    check_permission(&claims, "orders:read")?;

    let orders = OrderRepository::find_all(&pool).await?;
    Ok(Json(orders.into_iter().map(Into::into).collect()))
}

pub async fn create_order(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Json(req): Json<CreateOrderRequest>,
) -> Result<Json<OrderResponse>, ApiError> {
    check_permission(&claims, "orders:create")?;

    let order = OrderRepository::create(&pool, req).await?;
    Ok(Json(order.into()))
}

// update 和 delete 方法同理
```

#### 6. 注册路由
```rust
// src/api/mod.rs
let protected_routes = Router::new()
    .route("/orders",
        get(routes::list_orders)
        .post(routes::create_order))
    .route("/orders/{id}",
        get(routes::get_order)
        .put(routes::update_order)
        .delete(routes::delete_order))
    // ... 其他路由
    .layer(axum_middleware::from_fn_with_state(
        state.clone(),
        middleware::auth_middleware,
    ));
```

#### 7. 更新用户权限
```sql
-- 给用户添加权限
UPDATE users
SET permissions = '["orders:read", "orders:create"]'::jsonb
WHERE username = 'user1';

-- 或使用通配符
UPDATE users
SET permissions = '["orders:*"]'::jsonb
WHERE username = 'manager';
```

### 参考实现

查看 **suppliers** 相关代码获取完整示例：
- `src/api/routes/suppliers.rs` - 路由实现（含权限检查）
- `src/db/repositories/suppliers.rs` - 数据访问层
- `src/dto/suppliers.rs` - 数据传输对象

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
