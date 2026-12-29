# 功能开发完整指南

> 本文保留早期架构和开发背景。当前命令、数据库结构与认证约定请以[项目说明](../README.md)、[升级说明](UPGRADE.md)及 [API 文档](../api-server/README.md)为准。

本指南以添加 **产品管理 (Products)** 功能为完整示例，展示从数据库到前端的完整开发流程。

## 目录

1. [开发流程总览](#开发流程总览)
2. [步骤 1: 数据库层](#步骤-1-数据库层)
3. [步骤 2: 后端 API 实现](#步骤-2-后端-api-实现)
4. [步骤 3: 前端集成](#步骤-3-前端集成)
5. [步骤 4: 权限配置](#步骤-4-权限配置)
6. [步骤 5: 测试验证](#步骤-5-测试验证)
7. [开发检查清单](#开发检查清单)
8. [常见问题](#常见问题)
9. [进阶主题](#进阶主题)

---

## 开发流程总览

```
1. 数据库层（Database）
   ↓
2. 后端 API（Backend）
   ↓
3. 前端集成（Frontend）
   ↓
4. 权限配置（Permissions）
   ↓
5. 测试验证（Testing)
```

**开发原则**:
- 由下至上：先数据库、再后端、最后前端
- 逐层测试：每一层完成后立即测试
- 类型安全：TypeScript + Rust 提供端到端类型检查
- 权限优先：所有业务功能都应有权限控制

---

## 步骤 1: 数据库层

### 1.1 创建数据库迁移

```bash
cd api-server
sqlx migrate add create_products
```

这将生成文件：`api-server/migrations/YYYYMMDDHHMMSS_create_products.sql`

### 1.2 编写迁移 SQL

**文件**: `api-server/migrations/YYYYMMDDHHMMSS_create_products.sql`

```sql
-- Create products table
CREATE TABLE products (
    id BIGSERIAL PRIMARY KEY,
    name VARCHAR(255) NOT NULL,
    sku VARCHAR(100) UNIQUE NOT NULL,
    description TEXT,
    price DECIMAL(10, 2) NOT NULL,
    stock_quantity INTEGER NOT NULL DEFAULT 0,
    category VARCHAR(100),
    is_active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Indexes for common queries
CREATE INDEX idx_products_sku ON products(sku);
CREATE INDEX idx_products_category ON products(category);
CREATE INDEX idx_products_is_active ON products(is_active);

-- Trigger to auto-update updated_at
CREATE OR REPLACE FUNCTION update_updated_at_column()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = NOW();
    RETURN NEW;
END;
$$ language 'plpgsql';

CREATE TRIGGER update_products_updated_at
    BEFORE UPDATE ON products
    FOR EACH ROW
    EXECUTE FUNCTION update_updated_at_column();
```

**设计要点**:
- 使用 `BIGSERIAL` 作为主键
- 添加 `is_active` 实现软删除
- 添加时间戳字段并自动更新
- 为常用查询字段添加索引
- 使用 `DECIMAL` 存储货币金额

### 1.3 运行迁移

```bash
sqlx migrate run  # DATABASE_URL comes from the environment
```

### 1.4 验证

```sql
-- 连接数据库查看表结构
psql $DATABASE_URL

\d products

-- 应该看到完整的表结构和索引
```

---

## 步骤 2: 后端 API 实现

### 2.1 添加 Model

**文件**: `api-server/src/db/models.rs`

在文件末尾添加：

```rust
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Product {
    pub id: i64,
    pub name: String,
    pub sku: String,
    pub description: Option<String>,
    #[sqlx(try_from = "sqlx::types::Decimal")]
    pub price: rust_decimal::Decimal,
    pub stock_quantity: i32,
    pub category: Option<String>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
```

**注意**: 添加依赖到 `api-server/Cargo.toml`:

```toml
[dependencies]
# ... 其他依赖
rust_decimal = { version = "1.36", features = ["serde"] }
```

**要点**:
- 使用 `rust_decimal::Decimal` 处理金额（精确）
- `Option<T>` 对应 SQL 的 nullable 字段
- `#[sqlx(try_from)]` 用于类型转换

### 2.2 创建 Repository

**文件**: `api-server/src/db/repositories/products.rs` (新建)

```rust
use crate::db::models::Product;
use sqlx::PgPool;

pub struct ProductRepository;

impl ProductRepository {
    /// Get all active products
    pub async fn find_all(pool: &PgPool) -> Result<Vec<Product>, sqlx::Error> {
        sqlx::query_as!(
            Product,
            "SELECT * FROM products WHERE is_active = true ORDER BY created_at DESC"
        )
        .fetch_all(pool)
        .await
    }

    /// Get product by ID
    pub async fn find_by_id(pool: &PgPool, id: i64) -> Result<Option<Product>, sqlx::Error> {
        sqlx::query_as!(Product, "SELECT * FROM products WHERE id = $1", id)
            .fetch_optional(pool)
            .await
    }

    /// Get product by SKU
    pub async fn find_by_sku(
        pool: &PgPool,
        sku: &str,
    ) -> Result<Option<Product>, sqlx::Error> {
        sqlx::query_as!(Product, "SELECT * FROM products WHERE sku = $1", sku)
            .fetch_optional(pool)
            .await
    }

    /// Create new product
    pub async fn create(
        pool: &PgPool,
        name: &str,
        sku: &str,
        description: Option<&str>,
        price: rust_decimal::Decimal,
        stock_quantity: i32,
        category: Option<&str>,
    ) -> Result<Product, sqlx::Error> {
        sqlx::query_as!(
            Product,
            r#"
            INSERT INTO products (name, sku, description, price, stock_quantity, category)
            VALUES ($1, $2, $3, $4, $5, $6)
            RETURNING *
            "#,
            name,
            sku,
            description,
            price,
            stock_quantity,
            category
        )
        .fetch_one(pool)
        .await
    }

    /// Update product
    pub async fn update(
        pool: &PgPool,
        id: i64,
        name: &str,
        description: Option<&str>,
        price: rust_decimal::Decimal,
        stock_quantity: i32,
        category: Option<&str>,
    ) -> Result<Product, sqlx::Error> {
        sqlx::query_as!(
            Product,
            r#"
            UPDATE products
            SET name = $2, description = $3, price = $4, stock_quantity = $5, category = $6
            WHERE id = $1
            RETURNING *
            "#,
            id,
            name,
            description,
            price,
            stock_quantity,
            category
        )
        .fetch_one(pool)
        .await
    }

    /// Delete product (soft delete)
    pub async fn delete(pool: &PgPool, id: i64) -> Result<(), sqlx::Error> {
        sqlx::query!("UPDATE products SET is_active = false WHERE id = $1", id)
            .execute(pool)
            .await?;
        Ok(())
    }
}
```

**文件**: `api-server/src/db/repositories/mod.rs`

添加：
```rust
pub mod products;  // 新增
pub use products::ProductRepository;  // 新增
```

**要点**:
- 使用 `sqlx::query_as!` 宏进行编译时类型检查
- 软删除：标记 `is_active = false` 而不是真删除
- `RETURNING *` 返回插入/更新后的完整记录

### 2.3 创建 DTOs

**文件**: `api-server/src/dto/products.rs` (新建)

```rust
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct CreateProductRequest {
    pub name: String,
    pub sku: String,
    pub description: Option<String>,
    pub price: Decimal,
    pub stock_quantity: i32,
    pub category: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateProductRequest {
    pub name: String,
    pub description: Option<String>,
    pub price: Decimal,
    pub stock_quantity: i32,
    pub category: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ProductResponse {
    pub id: i64,
    pub name: String,
    pub sku: String,
    pub description: Option<String>,
    pub price: Decimal,
    pub stock_quantity: i32,
    pub category: Option<String>,
    pub is_active: bool,
}

impl From<crate::db::models::Product> for ProductResponse {
    fn from(product: crate::db::models::Product) -> Self {
        Self {
            id: product.id,
            name: product.name,
            sku: product.sku,
            description: product.description,
            price: product.price,
            stock_quantity: product.stock_quantity,
            category: product.category,
            is_active: product.is_active,
        }
    }
}
```

**文件**: `api-server/src/dto/mod.rs`

添加：
```rust
pub mod products;  // 新增
pub use products::*;  // 新增
```

**要点**:
- Request DTOs：用于接收客户端数据
- Response DTOs：用于返回给客户端（不含敏感字段）
- `From` trait：自动转换 Model → Response

### 2.4 创建 API Routes

**文件**: `api-server/src/api/routes/products.rs` (新建)

```rust
use crate::api::error::ApiError;
use crate::db::repositories::ProductRepository;
use crate::dto::{CreateProductRequest, ProductResponse, UpdateProductRequest};
use axum::{
    extract::{Path, State},
    Json,
};
use sqlx::PgPool;

/// GET /api/products - Get all products
pub async fn list_products(
    State(pool): State<PgPool>,
) -> Result<Json<Vec<ProductResponse>>, ApiError> {
    let products = ProductRepository::find_all(&pool).await?;
    let responses: Vec<ProductResponse> = products.into_iter().map(Into::into).collect();
    Ok(Json(responses))
}

/// GET /api/products/:id - Get product by ID
pub async fn get_product(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<Json<ProductResponse>, ApiError> {
    let product = ProductRepository::find_by_id(&pool, id)
        .await?
        .ok_or(ApiError::NotFound(format!("Product {} not found", id)))?;
    Ok(Json(product.into()))
}

/// POST /api/products - Create new product
pub async fn create_product(
    State(pool): State<PgPool>,
    Json(payload): Json<CreateProductRequest>,
) -> Result<Json<ProductResponse>, ApiError> {
    // Check if SKU already exists
    if ProductRepository::find_by_sku(&pool, &payload.sku)
        .await?
        .is_some()
    {
        return Err(ApiError::BadRequest(format!(
            "Product with SKU {} already exists",
            payload.sku
        )));
    }

    let product = ProductRepository::create(
        &pool,
        &payload.name,
        &payload.sku,
        payload.description.as_deref(),
        payload.price,
        payload.stock_quantity,
        payload.category.as_deref(),
    )
    .await?;

    Ok(Json(product.into()))
}

/// PUT /api/products/:id - Update product
pub async fn update_product(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
    Json(payload): Json<UpdateProductRequest>,
) -> Result<Json<ProductResponse>, ApiError> {
    let product = ProductRepository::update(
        &pool,
        id,
        &payload.name,
        payload.description.as_deref(),
        payload.price,
        payload.stock_quantity,
        payload.category.as_deref(),
    )
    .await?;

    Ok(Json(product.into()))
}

/// DELETE /api/products/:id - Delete product (soft delete)
pub async fn delete_product(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<Json<()>, ApiError> {
    ProductRepository::delete(&pool, id).await?;
    Ok(Json(()))
}
```

**文件**: `api-server/src/api/routes/mod.rs`

添加：
```rust
pub mod products;  // 新增
pub use products::*;  // 新增
```

**要点**:
- 使用 Axum extractors：`State`（数据库池）、`Path`（路径参数）、`Json`（请求体）
- 业务验证：创建前检查 SKU 唯一性
- 错误处理：使用 `?` 和自定义 `ApiError`

### 2.5 注册路由

**文件**: `api-server/src/api/mod.rs`

在 `create_router` 函数中的 `protected_routes` 添加：

```rust
// Protected routes (authentication required)
let protected_routes: Router<AppState> = Router::new()
    .route("/auth/me", get(routes::me))
    // 新增产品路由
    .route("/products", get(routes::list_products))
    .route("/products/:id", get(routes::get_product))
    .route("/products", post(routes::create_product))
    .route("/products/:id", put(routes::update_product))
    .route("/products/:id", delete(routes::delete_product))
    .layer(axum_middleware::from_fn_with_state(
        state.clone(),
        middleware::auth_middleware,
    ));
```

**要点**:
- 所有产品路由都在 `protected_routes` 下，需要 JWT 认证
- RESTful 路由设计：
  - `GET /products` - 列表
  - `GET /products/:id` - 详情
  - `POST /products` - 创建
  - `PUT /products/:id` - 更新
  - `DELETE /products/:id` - 删除

### 2.6 编译检查

```bash
cd api-server
cargo build
```

如果出现 SQLx 编译错误，确保数据库已运行且迁移已执行。

---

## 步骤 3: 前端集成

### 3.1 添加 API 客户端

**文件**: `src/lib/api/client.ts`

在文件末尾添加：

```typescript
// ===== Products API =====

export interface Product {
	id: number;
	name: string;
	sku: string;
	description?: string;
	price: number;
	stock_quantity: number;
	category?: string;
	is_active: boolean;
}

export interface CreateProductRequest {
	name: string;
	sku: string;
	description?: string;
	price: number;
	stock_quantity: number;
	category?: string;
}

export interface UpdateProductRequest {
	name: string;
	description?: string;
	price: number;
	stock_quantity: number;
	category?: string;
}

// Get all products
export async function getProductsApi(): Promise<Product[]> {
	return apiRequest<Product[]>('/products');
}

// Get single product
export async function getProductApi(id: number): Promise<Product> {
	return apiRequest<Product>(`/products/${id}`);
}

// Create product
export async function createProductApi(data: CreateProductRequest): Promise<Product> {
	return apiRequest<Product>('/products', {
		method: 'POST',
		body: JSON.stringify(data),
	});
}

// Update product
export async function updateProductApi(id: number, data: UpdateProductRequest): Promise<Product> {
	return apiRequest<Product>(`/products/${id}`, {
		method: 'PUT',
		body: JSON.stringify(data),
	});
}

// Delete product
export async function deleteProductApi(id: number): Promise<void> {
	return apiRequest<void>(`/products/${id}`, {
		method: 'DELETE',
	});
}
```

**要点**:
- TypeScript 接口与后端 DTOs 对应
- 使用已有的 `apiRequest` 函数（自动处理认证、错误）

### 3.2 创建产品列表页面

**文件**: `src/routes/app/products/index.svelte` (新建)

```svelte
<script lang="ts">
	import { onMount } from 'svelte';
	import { getProductsApi, deleteProductApi, type Product } from '$lib/api/client';
	import { messageBox } from '$lib/utils/message-box';

	let products = $state<Product[]>([]);
	let loading = $state(true);

	async function loadProducts() {
		try {
			loading = true;
			products = await getProductsApi();
		} catch (err: any) {
			messageBox.toast.error(err.message || '加载产品失败');
		} finally {
			loading = false;
		}
	}

	async function handleDelete(product: Product) {
		const confirmed = await messageBox.confirm({
			title: '确认删除',
			message: `确定要删除产品 "${product.name}" 吗？`,
		});

		if (confirmed) {
			try {
				await deleteProductApi(product.id);
				messageBox.toast.success('删除成功');
				loadProducts();
			} catch (err: any) {
				messageBox.toast.error(err.message || '删除失败');
			}
		}
	}

	onMount(() => {
		loadProducts();
	});
</script>

<div class="container mx-auto p-6">
	<div class="mb-6 flex items-center justify-between">
		<h1 class="text-3xl font-bold">产品管理</h1>
		<a href="/app/products/new" class="rounded bg-primary px-4 py-2 text-primary-foreground">
			添加产品
		</a>
	</div>

	{#if loading}
		<div class="text-center">加载中...</div>
	{:else if products.length === 0}
		<div class="text-center text-muted-foreground">暂无产品</div>
	{:else}
		<div class="overflow-x-auto rounded-lg border">
			<table class="min-w-full divide-y divide-gray-200">
				<thead class="bg-gray-50">
					<tr>
						<th class="px-6 py-3 text-left text-xs font-medium uppercase text-gray-500">
							SKU
						</th>
						<th class="px-6 py-3 text-left text-xs font-medium uppercase text-gray-500">
							名称
						</th>
						<th class="px-6 py-3 text-left text-xs font-medium uppercase text-gray-500">
							价格
						</th>
						<th class="px-6 py-3 text-left text-xs font-medium uppercase text-gray-500">
							库存
						</th>
						<th class="px-6 py-3 text-left text-xs font-medium uppercase text-gray-500">
							分类
						</th>
						<th class="px-6 py-3 text-right text-xs font-medium uppercase text-gray-500">
							操作
						</th>
					</tr>
				</thead>
				<tbody class="divide-y divide-gray-200 bg-white">
					{#each products as product}
						<tr class="hover:bg-gray-50">
							<td class="whitespace-nowrap px-6 py-4 text-sm text-gray-900">
								{product.sku}
							</td>
							<td class="px-6 py-4 text-sm text-gray-900">{product.name}</td>
							<td class="whitespace-nowrap px-6 py-4 text-sm text-gray-900">
								¥{product.price.toFixed(2)}
							</td>
							<td class="whitespace-nowrap px-6 py-4 text-sm text-gray-900">
								{product.stock_quantity}
							</td>
							<td class="whitespace-nowrap px-6 py-4 text-sm text-gray-500">
								{product.category || '-'}
							</td>
							<td class="whitespace-nowrap px-6 py-4 text-right text-sm font-medium">
								<a
									href="/app/products/{product.id}/edit"
									class="text-primary hover:text-primary/80"
								>
									编辑
								</a>
								<button
									onclick={() => handleDelete(product)}
									class="ml-4 text-destructive hover:text-destructive/80"
								>
									删除
								</button>
							</td>
						</tr>
					{/each}
				</tbody>
			</table>
		</div>
	{/if}
</div>
```

### 3.3 创建产品表单页面

**文件**: `src/routes/app/products/new.svelte` (新建)

```svelte
<script lang="ts">
	import { goto } from '@roxi/routify';
	import { createProductApi, type CreateProductRequest } from '$lib/api/client';
	import { messageBox } from '$lib/utils/message-box';

	let form = $state<CreateProductRequest>({
		name: '',
		sku: '',
		description: '',
		price: 0,
		stock_quantity: 0,
		category: '',
	});

	let submitting = $state(false);

	async function handleSubmit(e: Event) {
		e.preventDefault();

		try {
			submitting = true;
			await createProductApi(form);
			messageBox.toast.success('产品创建成功');
			$goto('/app/products');
		} catch (err: any) {
			messageBox.toast.error(err.message || '创建失败');
		} finally {
			submitting = false;
		}
	}
</script>

<div class="container mx-auto max-w-2xl p-6">
	<h1 class="mb-6 text-3xl font-bold">添加产品</h1>

	<form onsubmit={handleSubmit} class="space-y-6">
		<div>
			<label for="name" class="block text-sm font-medium">产品名称 *</label>
			<input
				id="name"
				type="text"
				bind:value={form.name}
				required
				class="mt-1 block w-full rounded-md border border-input bg-background px-3 py-2"
			/>
		</div>

		<div>
			<label for="sku" class="block text-sm font-medium">SKU *</label>
			<input
				id="sku"
				type="text"
				bind:value={form.sku}
				required
				class="mt-1 block w-full rounded-md border border-input bg-background px-3 py-2"
			/>
		</div>

		<div class="grid grid-cols-2 gap-4">
			<div>
				<label for="price" class="block text-sm font-medium">价格 *</label>
				<input
					id="price"
					type="number"
					step="0.01"
					min="0"
					bind:value={form.price}
					required
					class="mt-1 block w-full rounded-md border border-input bg-background px-3 py-2"
				/>
			</div>

			<div>
				<label for="stock" class="block text-sm font-medium">库存数量 *</label>
				<input
					id="stock"
					type="number"
					min="0"
					bind:value={form.stock_quantity}
					required
					class="mt-1 block w-full rounded-md border border-input bg-background px-3 py-2"
				/>
			</div>
		</div>

		<div>
			<label for="category" class="block text-sm font-medium">分类</label>
			<input
				id="category"
				type="text"
				bind:value={form.category}
				class="mt-1 block w-full rounded-md border border-input bg-background px-3 py-2"
			/>
		</div>

		<div>
			<label for="description" class="block text-sm font-medium">描述</label>
			<textarea
				id="description"
				bind:value={form.description}
				rows="4"
				class="mt-1 block w-full rounded-md border border-input bg-background px-3 py-2"
			></textarea>
		</div>

		<div class="flex gap-4">
			<button
				type="submit"
				disabled={submitting}
				class="rounded bg-primary px-4 py-2 text-primary-foreground disabled:opacity-50"
			>
				{submitting ? '提交中...' : '创建产品'}
			</button>
			<a
				href="/app/products"
				class="rounded border border-input bg-background px-4 py-2 hover:bg-accent"
			>
				取消
			</a>
		</div>
	</form>
</div>
```

**要点**:
- 使用 Svelte 5 Runes API（`$state`、`$goto`）
- 表单验证通过 HTML5 和后端双重检查
- 统一的错误提示（`messageBox`）

---

## 步骤 4: 权限配置

### 4.1 添加权限定义

**文件**: `src/lib/navigation/app-nav.ts`

```typescript
export type AppNavKey =
	| 'dashboard'
	| 'inventory'
	| 'products'    // 新增
	| 'orders'
	| 'customers'
	| 'settings';

export const allAppNavKeys: AppNavKey[] = [
	'dashboard',
	'inventory',
	'products',    // 新增
	'orders',
	'customers',
	'settings',
];
```

在 `appNavItems` 数组中添加：

```typescript
import { Package } from 'lucide-svelte';  // 导入图标

export const appNavItems: AppNavItem[] = [
	// ... 其他导航项
	{
		title: '产品管理',
		url: '/app/products',
		icon: Package,
		key: 'products',
	},
	// ...
];
```

### 4.2 配置路由守卫

**文件**: `src/routes/_module.svelte`

在 `getRequiredPermission` 函数中添加：

```typescript
function getRequiredPermission(path: string): AppNavKey | null {
	if (path.startsWith('/app/dashboard')) return 'dashboard';
	if (path.startsWith('/app/inventory')) return 'inventory';
	if (path.startsWith('/app/products')) return 'products';  // 新增
	if (path.startsWith('/app/orders')) return 'orders';
	if (path.startsWith('/app/customers')) return 'customers';
	if (path.startsWith('/app/settings')) return 'settings';
	return null;
}
```

### 4.3 更新用户权限

在数据库中为测试用户添加权限：

```sql
-- 给 admin 用户添加产品权限
UPDATE users
SET permissions = jsonb_insert(permissions, '{999}', '"products"')
WHERE username = 'admin' AND NOT permissions @> '["products"]';

-- 或者直接设置所有权限（超级管理员）
UPDATE users
SET permissions = '["*"]'::jsonb
WHERE username = 'admin';
```

---

## 步骤 5: 测试验证

### 5.1 后端 API 测试

```bash
# 1. 获取 JWT Token
TOKEN=$(curl -s -X POST http://localhost:3000/api/auth/login \
  -H "Content-Type: application/json" \
  -d '{"username":"admin","password":"admin123"}' | jq -r '.token')

echo "Token: $TOKEN"

# 2. 创建产品
curl -X POST http://localhost:3000/api/products \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{
    "name": "测试产品",
    "sku": "TEST001",
    "description": "这是一个测试产品",
    "price": 99.99,
    "stock_quantity": 100,
    "category": "测试分类"
  }' | jq .

# 3. 获取产品列表
curl -s http://localhost:3000/api/products \
  -H "Authorization: Bearer $TOKEN" | jq .

# 4. 获取单个产品
curl -s http://localhost:3000/api/products/1 \
  -H "Authorization: Bearer $TOKEN" | jq .

# 5. 更新产品
curl -X PUT http://localhost:3000/api/products/1 \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{
    "name": "更新后的产品",
    "description": "更新后的描述",
    "price": 149.99,
    "stock_quantity": 50,
    "category": "新分类"
  }' | jq .

# 6. 删除产品
curl -X DELETE http://localhost:3000/api/products/1 \
  -H "Authorization: Bearer $TOKEN"
```

### 5.2 前端功能测试

1. 启动应用:
   ```bash
   pnpm tauri dev
   ```

2. 登录系统（admin / admin123）

3. 访问产品管理页面

4. 测试功能：
   - ✅ 查看产品列表
   - ✅ 添加新产品
   - ✅ 编辑产品
   - ✅ 删除产品
   - ✅ 权限检查（未授权用户无法访问）

---

## 开发检查清单

### 后端开发
- [ ] 创建数据库迁移文件
- [ ] 编写 SQL（表结构、索引、触发器）
- [ ] 运行迁移并验证表结构
- [ ] 添加 Model 定义到 `models.rs`
- [ ] 实现 Repository 层（CRUD 方法）
- [ ] 创建 Request/Response DTOs
- [ ] 实现 API Routes handlers
- [ ] 注册路由到 Router
- [ ] 添加业务验证逻辑
- [ ] 添加错误处理
- [ ] 使用 curl 测试所有端点
- [ ] 检查编译警告

### 前端开发
- [ ] 添加 TypeScript 接口定义
- [ ] 实现 API 客户端函数
- [ ] 创建列表页面组件
- [ ] 创建新建/编辑表单页面
- [ ] 添加加载状态处理
- [ ] 添加错误提示
- [ ] 添加权限到 `AppNavKey`
- [ ] 配置路由守卫
- [ ] 更新导航菜单
- [ ] 添加图标
- [ ] 更新用户权限（数据库）
- [ ] 测试所有功能
- [ ] 检查 TypeScript 错误

### 可选增强
- [ ] 添加搜索功能
- [ ] 添加分页
- [ ] 添加排序
- [ ] 添加过滤器
- [ ] 添加批量操作
- [ ] 添加导入/导出
- [ ] 添加字段验证
- [ ] 优化 UI/UX
- [ ] 添加单元测试
- [ ] 添加集成测试

---

## 常见问题

### Q1: SQLx 编译报错找不到表？

**A**: SQLx 在编译时会检查数据库。确保：
1. 数据库正在运行
2. `DATABASE_URL` 环境变量正确
3. 已运行迁移 `sqlx migrate run`
4. 表已创建

```bash
# 验证
psql $DATABASE_URL -c "\dt"
```

### Q2: 如何添加字段验证？

**A**: 有多种方式：

1. **HTML5 验证**（前端）：
   ```html
   <input type="number" min="0" max="9999" required />
   ```

2. **后端 DTO 验证**：
   使用 `validator` crate：
   ```toml
   validator = { version = "0.16", features = ["derive"] }
   ```
   ```rust
   use validator::Validate;

   #[derive(Deserialize, Validate)]
   pub struct CreateProductRequest {
       #[validate(length(min = 1, max = 255))]
       pub name: String,

       #[validate(range(min = 0))]
       pub price: Decimal,
   }
   ```

3. **Repository 层验证**：
   ```rust
   if price < Decimal::ZERO {
       return Err(sqlx::Error::Protocol("Price cannot be negative".into()));
   }
   ```

### Q3: 权限检查在哪里？

**A**: 分两层：
1. **JWT 认证**：`auth_middleware` 自动检查所有 `protected_routes`
2. **业务权限**：前端路由守卫检查 `_module.svelte` 中的 `getRequiredPermission`

后端不检查业务权限（如 "products"），只验证 JWT 有效性。业务权限由前端控制页面访问。

### Q4: 如何处理关联数据（外键）？

**A**: 使用 JOIN 查询：

```rust
#[derive(Debug, Serialize, FromRow)]
pub struct ProductWithCategory {
    #[sqlx(flatten)]
    pub product: Product,
    pub category_name: Option<String>,
}

pub async fn find_all_with_categories(pool: &PgPool) -> Result<Vec<ProductWithCategory>, sqlx::Error> {
    sqlx::query_as!(
        ProductWithCategory,
        r#"
        SELECT p.*, c.name as category_name
        FROM products p
        LEFT JOIN categories c ON p.category_id = c.id
        WHERE p.is_active = true
        "#
    )
    .fetch_all(pool)
    .await
}
```

### Q5: 如何添加事务？

**A**: 使用 `pool.begin()`:

```rust
pub async fn transfer_stock(
    pool: &PgPool,
    from_id: i64,
    to_id: i64,
    quantity: i32,
) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;

    // 减少源产品库存
    sqlx::query!(
        "UPDATE products SET stock_quantity = stock_quantity - $1 WHERE id = $2",
        quantity,
        from_id
    )
    .execute(&mut *tx)
    .await?;

    // 增加目标产品库存
    sqlx::query!(
        "UPDATE products SET stock_quantity = stock_quantity + $1 WHERE id = $2",
        quantity,
        to_id
    )
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(())
}
```

### Q6: 前端如何处理 Decimal 类型？

**A**: Rust 的 `Decimal` 序列化为 JSON 字符串或数字。前端用 `number`:

```typescript
// 后端返回：{"price": "99.99"} 或 {"price": 99.99}
export interface Product {
	price: number;  // TypeScript 用 number
}

// 显示时格式化
¥{product.price.toFixed(2)}
```

### Q7: 如何调试 API 错误？

**A**:
1. 查看后端日志：`RUST_LOG=debug cargo run`
2. 使用浏览器开发者工具 Network 面板
3. 后端返回详细错误信息（`ApiError`）
4. 前端 `messageBox.toast.error()` 显示错误

---

## 进阶主题

### 添加服务层（可选）

当业务逻辑复杂时，在 Repository 和 Routes 之间添加 Service 层：

**文件**: `api-server/src/services/products.rs`

```rust
use crate::db::models::Product;
use crate::db::repositories::ProductRepository;
use crate::dto::CreateProductRequest;
use sqlx::PgPool;

pub struct ProductService;

impl ProductService {
    /// Create product with business validation
    pub async fn create_product(
        pool: &PgPool,
        request: CreateProductRequest,
    ) -> Result<Product, ServiceError> {
        // 业务规则验证
        if request.price < rust_decimal::Decimal::ZERO {
            return Err(ServiceError::InvalidPrice);
        }

        // 检查重复
        if ProductRepository::find_by_sku(pool, &request.sku).await?.is_some() {
            return Err(ServiceError::DuplicateSku);
        }

        // 创建产品
        let product = ProductRepository::create(
            pool,
            &request.name,
            &request.sku,
            request.description.as_deref(),
            request.price,
            request.stock_quantity,
            request.category.as_deref(),
        )
        .await?;

        // 发送事件、记录日志等
        // ...

        Ok(product)
    }
}
```

### 添加分页

**后端**:
```rust
#[derive(Deserialize)]
pub struct PaginationParams {
    pub page: Option<i64>,
    pub per_page: Option<i64>,
}

pub async fn list_products_paginated(
    State(pool): State<PgPool>,
    Query(params): Query<PaginationParams>,
) -> Result<Json<PaginatedResponse<Product>>, ApiError> {
    let page = params.page.unwrap_or(1).max(1);
    let per_page = params.per_page.unwrap_or(20).min(100);
    let offset = (page - 1) * per_page;

    let products = sqlx::query_as!(
        Product,
        "SELECT * FROM products WHERE is_active = true LIMIT $1 OFFSET $2",
        per_page,
        offset
    )
    .fetch_all(&pool)
    .await?;

    let total = sqlx::query_scalar!("SELECT COUNT(*) FROM products WHERE is_active = true")
        .fetch_one(&pool)
        .await?;

    Ok(Json(PaginatedResponse {
        data: products,
        page,
        per_page,
        total: total.unwrap_or(0),
    }))
}
```

### 添加搜索/过滤

```rust
#[derive(Deserialize)]
pub struct ProductFilters {
    pub search: Option<String>,
    pub category: Option<String>,
    pub min_price: Option<Decimal>,
    pub max_price: Option<Decimal>,
}

pub async fn list_products_filtered(
    State(pool): State<PgPool>,
    Query(filters): Query<ProductFilters>,
) -> Result<Json<Vec<Product>>, ApiError> {
    let mut query = "SELECT * FROM products WHERE is_active = true".to_string();
    let mut conditions = vec![];

    if let Some(search) = &filters.search {
        conditions.push(format!("(name ILIKE '%{}%' OR sku ILIKE '%{}%')", search, search));
    }

    if let Some(category) = &filters.category {
        conditions.push(format!("category = '{}'", category));
    }

    if !conditions.is_empty() {
        query.push_str(&format!(" AND {}", conditions.join(" AND ")));
    }

    // 使用 query_as 而不是 query_as! 以支持动态查询
    let products = sqlx::query_as::<_, Product>(&query)
        .fetch_all(&pool)
        .await?;

    Ok(Json(products))
}
```

### 添加 WebSocket 实时更新

在 Axum 中添加 WebSocket 支持，当产品变更时推送给所有连接的客户端。

**后端 (Axum)**:
```rust
use axum::{
    extract::ws::{WebSocket, WebSocketUpgrade},
    response::Response,
};

pub async fn products_ws(ws: WebSocketUpgrade) -> Response {
    ws.on_upgrade(handle_socket)
}

async fn handle_socket(mut socket: WebSocket) {
    // 实时推送产品变更
}
```

**前端 (Svelte)**:
```typescript
const ws = new WebSocket('ws://localhost:3000/api/products/ws');
ws.onmessage = (event) => {
    const updated = JSON.parse(event.data);
    // 更新产品列表
};
```

### 添加缓存层

使用 Redis 缓存热门查询：

```toml
redis = { version = "0.24", features = ["tokio-comp"] }
```

```rust
use redis::AsyncCommands;

pub async fn get_product_cached(
    pool: &PgPool,
    redis: &redis::Client,
    id: i64,
) -> Result<Product, Error> {
    let key = format!("product:{}", id);

    // 尝试从 Redis 获取
    let mut conn = redis.get_async_connection().await?;
    if let Ok(cached) = conn.get::<_, String>(&key).await {
        return Ok(serde_json::from_str(&cached)?);
    }

    // 从数据库获取
    let product = ProductRepository::find_by_id(pool, id).await?;

    // 缓存到 Redis（TTL 5分钟）
    let _: () = conn.set_ex(&key, serde_json::to_string(&product)?, 300).await?;

    Ok(product)
}
```

---

## 总结

遵循本指南的 5 个步骤，你可以快速添加任何新功能：

1. **数据库层** - 定义数据结构
2. **后端 API** - 实现业务逻辑
3. **前端集成** - 创建用户界面
4. **权限配置** - 控制访问权限
5. **测试验证** - 确保功能正常

**核心原则**:
- 类型安全：Rust + TypeScript 端到端检查
- 清晰分层：Database → Repository → Routes → API Client → UI
- 权限优先：所有功能都有权限控制
- 测试驱动：每层完成后立即测试

祝开发顺利！🚀
