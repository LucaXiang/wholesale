# 开发快速参考

## 代码模板

### 数据库迁移模板

```sql
-- Create {feature} table
CREATE TABLE {table_name} (
    id BIGSERIAL PRIMARY KEY,
    -- 业务字段
    name VARCHAR(255) NOT NULL,
    -- 可选字段
    description TEXT,
    -- 金额字段
    price DECIMAL(10, 2),
    -- 数量字段
    quantity INTEGER DEFAULT 0,
    -- 软删除
    is_active BOOLEAN NOT NULL DEFAULT true,
    -- 时间戳
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 索引
CREATE INDEX idx_{table}_name ON {table_name}(name);
CREATE INDEX idx_{table}_is_active ON {table_name}(is_active);

-- 自动更新 updated_at 触发器
CREATE TRIGGER update_{table}_updated_at
    BEFORE UPDATE ON {table_name}
    FOR EACH ROW
    EXECUTE FUNCTION update_updated_at_column();
```

### Model 模板

```rust
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct {Model} {
    pub id: i64,
    pub name: String,
    pub description: Option<String>,
    #[sqlx(try_from = "sqlx::types::Decimal")]
    pub price: rust_decimal::Decimal,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
```

### Repository 模板

```rust
use crate::db::models::{Model};
use sqlx::PgPool;

pub struct {Model}Repository;

impl {Model}Repository {
    pub async fn find_all(pool: &PgPool) -> Result<Vec<{Model}>, sqlx::Error> {
        sqlx::query_as!(
            {Model},
            "SELECT * FROM {table} WHERE is_active = true ORDER BY created_at DESC"
        )
        .fetch_all(pool)
        .await
    }

    pub async fn find_by_id(pool: &PgPool, id: i64) -> Result<Option<{Model}>, sqlx::Error> {
        sqlx::query_as!({Model}, "SELECT * FROM {table} WHERE id = $1", id)
            .fetch_optional(pool)
            .await
    }

    pub async fn create(
        pool: &PgPool,
        name: &str,
        description: Option<&str>,
    ) -> Result<{Model}, sqlx::Error> {
        sqlx::query_as!(
            {Model},
            "INSERT INTO {table} (name, description) VALUES ($1, $2) RETURNING *",
            name,
            description
        )
        .fetch_one(pool)
        .await
    }

    pub async fn update(
        pool: &PgPool,
        id: i64,
        name: &str,
    ) -> Result<{Model}, sqlx::Error> {
        sqlx::query_as!(
            {Model},
            "UPDATE {table} SET name = $2 WHERE id = $1 RETURNING *",
            id,
            name
        )
        .fetch_one(pool)
        .await
    }

    pub async fn delete(pool: &PgPool, id: i64) -> Result<(), sqlx::Error> {
        sqlx::query!("UPDATE {table} SET is_active = false WHERE id = $1", id)
            .execute(pool)
            .await?;
        Ok(())
    }
}
```

### DTOs 模板

```rust
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct Create{Model}Request {
    pub name: String,
    pub description: Option<String>,
    pub price: Decimal,
}

#[derive(Debug, Deserialize)]
pub struct Update{Model}Request {
    pub name: String,
    pub description: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct {Model}Response {
    pub id: i64,
    pub name: String,
    pub description: Option<String>,
    pub price: Decimal,
    pub is_active: bool,
}

impl From<crate::db::models::{Model}> for {Model}Response {
    fn from(model: crate::db::models::{Model}) -> Self {
        Self {
            id: model.id,
            name: model.name,
            description: model.description,
            price: model.price,
            is_active: model.is_active,
        }
    }
}
```

### Routes 模板

```rust
use crate::api::error::ApiError;
use crate::db::repositories::{Model}Repository;
use crate::dto::{Create{Model}Request, {Model}Response, Update{Model}Request};
use axum::{
    extract::{Path, State},
    Json,
};
use sqlx::PgPool;

pub async fn list_{resource}(
    State(pool): State<PgPool>,
) -> Result<Json<Vec<{Model}Response>>, ApiError> {
    let items = {Model}Repository::find_all(&pool).await?;
    let responses: Vec<{Model}Response> = items.into_iter().map(Into::into).collect();
    Ok(Json(responses))
}

pub async fn get_{resource}(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<Json<{Model}Response>, ApiError> {
    let item = {Model}Repository::find_by_id(&pool, id)
        .await?
        .ok_or(ApiError::NotFound(format!("{Model} {} not found", id)))?;
    Ok(Json(item.into()))
}

pub async fn create_{resource}(
    State(pool): State<PgPool>,
    Json(payload): Json<Create{Model}Request>,
) -> Result<Json<{Model}Response>, ApiError> {
    let item = {Model}Repository::create(
        &pool,
        &payload.name,
        payload.description.as_deref(),
    )
    .await?;
    Ok(Json(item.into()))
}

pub async fn update_{resource}(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
    Json(payload): Json<Update{Model}Request>,
) -> Result<Json<{Model}Response>, ApiError> {
    let item = {Model}Repository::update(&pool, id, &payload.name).await?;
    Ok(Json(item.into()))
}

pub async fn delete_{resource}(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<Json<()>, ApiError> {
    {Model}Repository::delete(&pool, id).await?;
    Ok(Json(()))
}
```

### 前端 API 客户端模板

```typescript
// TypeScript 接口
export interface {Model} {
	id: number;
	name: string;
	description?: string;
	price: number;
	is_active: boolean;
}

export interface Create{Model}Request {
	name: string;
	description?: string;
	price: number;
}

export interface Update{Model}Request {
	name: string;
	description?: string;
	price: number;
}

// API 函数
export async function get{Model}sApi(): Promise<{Model}[]> {
	return apiRequest<{Model}[]>('/{resource}');
}

export async function get{Model}Api(id: number): Promise<{Model}> {
	return apiRequest<{Model}>(`/{resource}/${id}`);
}

export async function create{Model}Api(data: Create{Model}Request): Promise<{Model}> {
	return apiRequest<{Model}>('/{resource}', {
		method: 'POST',
		body: JSON.stringify(data),
	});
}

export async function update{Model}Api(id: number, data: Update{Model}Request): Promise<{Model}> {
	return apiRequest<{Model}>(`/{resource}/${id}`, {
		method: 'PUT',
		body: JSON.stringify(data),
	});
}

export async function delete{Model}Api(id: number): Promise<void> {
	return apiRequest<void>(`/{resource}/${id}`, {
		method: 'DELETE',
	});
}
```

### Svelte 列表页面模板

```svelte
<script lang="ts">
	import { onMount } from 'svelte';
	import { get{Model}sApi, delete{Model}Api, type {Model} } from '$lib/api/client';
	import { messageBox } from '$lib/utils/message-box';

	let items = $state<{Model}[]>([]);
	let loading = $state(true);

	async function loadItems() {
		try {
			loading = true;
			items = await get{Model}sApi();
		} catch (err: any) {
			messageBox.toast.error(err.message || '加载失败');
		} finally {
			loading = false;
		}
	}

	async function handleDelete(item: {Model}) {
		const confirmed = await messageBox.confirm({
			title: '确认删除',
			message: `确定要删除 "${item.name}" 吗？`,
		});

		if (confirmed) {
			try {
				await delete{Model}Api(item.id);
				messageBox.toast.success('删除成功');
				loadItems();
			} catch (err: any) {
				messageBox.toast.error(err.message || '删除失败');
			}
		}
	}

	onMount(() => {
		loadItems();
	});
</script>

<div class="container mx-auto p-6">
	<div class="mb-6 flex items-center justify-between">
		<h1 class="text-3xl font-bold">{功能名称}</h1>
		<a href="/app/{resource}/new" class="rounded bg-primary px-4 py-2 text-primary-foreground">
			添加
		</a>
	</div>

	{#if loading}
		<div class="text-center">加载中...</div>
	{:else if items.length === 0}
		<div class="text-center text-muted-foreground">暂无数据</div>
	{:else}
		<div class="overflow-x-auto rounded-lg border">
			<table class="min-w-full divide-y divide-gray-200">
				<thead class="bg-gray-50">
					<tr>
						<th class="px-6 py-3 text-left text-xs font-medium uppercase text-gray-500">
							名称
						</th>
						<th class="px-6 py-3 text-right text-xs font-medium uppercase text-gray-500">
							操作
						</th>
					</tr>
				</thead>
				<tbody class="divide-y divide-gray-200 bg-white">
					{#each items as item}
						<tr class="hover:bg-gray-50">
							<td class="px-6 py-4 text-sm text-gray-900">{item.name}</td>
							<td class="whitespace-nowrap px-6 py-4 text-right text-sm font-medium">
								<a
									href="/app/{resource}/{item.id}/edit"
									class="text-primary hover:text-primary/80"
								>
									编辑
								</a>
								<button
									onclick={() => handleDelete(item)}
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

### Svelte 表单页面模板

```svelte
<script lang="ts">
	import { goto } from '@roxi/routify';
	import { create{Model}Api, type Create{Model}Request } from '$lib/api/client';
	import { messageBox } from '$lib/utils/message-box';

	let form = $state<Create{Model}Request>({
		name: '',
		description: '',
		price: 0,
	});

	let submitting = $state(false);

	async function handleSubmit(e: Event) {
		e.preventDefault();

		try {
			submitting = true;
			await create{Model}Api(form);
			messageBox.toast.success('创建成功');
			$goto('/app/{resource}');
		} catch (err: any) {
			messageBox.toast.error(err.message || '创建失败');
		} finally {
			submitting = false;
		}
	}
</script>

<div class="container mx-auto max-w-2xl p-6">
	<h1 class="mb-6 text-3xl font-bold">添加{功能名称}</h1>

	<form onsubmit={handleSubmit} class="space-y-6">
		<div>
			<label for="name" class="block text-sm font-medium">名称 *</label>
			<input
				id="name"
				type="text"
				bind:value={form.name}
				required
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
				{submitting ? '提交中...' : '创建'}
			</button>
			<a
				href="/app/{resource}"
				class="rounded border border-input bg-background px-4 py-2 hover:bg-accent"
			>
				取消
			</a>
		</div>
	</form>
</div>
```

## 命令速查

### 数据库

```bash
# 启动 PostgreSQL
docker-compose up -d

# 创建迁移
cd api-server
sqlx migrate add migration_name

# 运行迁移
DATABASE_URL=postgresql://crab_user:crab_password@localhost:5432/crab_wholesale sqlx migrate run

# 查看表结构
psql $DATABASE_URL -c "\d table_name"

# 查看所有表
psql $DATABASE_URL -c "\dt"
```

### 后端

```bash
# 编译检查
cd api-server
cargo build

# 运行开发服务器
cargo run

# 运行测试
cargo test

# 查看日志
RUST_LOG=debug cargo run
```

### 前端

```bash
# 开发服务器
pnpm dev

# Tauri 开发
pnpm tauri dev

# 类型检查
pnpm check

# 代码检查
pnpm lint

# 格式化
pnpm format
```

### API 测试

```bash
# 获取 Token
TOKEN=$(curl -s -X POST http://localhost:3000/api/auth/login \
  -H "Content-Type: application/json" \
  -d '{"username":"admin","password":"admin123"}' | jq -r '.token')

# GET 请求
curl -s http://localhost:3000/api/{resource} \
  -H "Authorization: Bearer $TOKEN" | jq .

# POST 请求
curl -X POST http://localhost:3000/api/{resource} \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"name":"test"}' | jq .

# PUT 请求
curl -X PUT http://localhost:3000/api/{resource}/1 \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"name":"updated"}' | jq .

# DELETE 请求
curl -X DELETE http://localhost:3000/api/{resource}/1 \
  -H "Authorization: Bearer $TOKEN"
```

## 文件位置速查

### 后端文件
- 迁移: `api-server/migrations/YYYYMMDDHHMMSS_*.sql`
- Model: `api-server/src/db/models.rs`
- Repository: `api-server/src/db/repositories/{feature}.rs`
- DTOs: `api-server/src/dto/{feature}.rs`
- Routes: `api-server/src/api/routes/{feature}.rs`
- 路由注册: `api-server/src/api/mod.rs`

### 前端文件
- API 客户端: `src/lib/api/client.ts`
- 列表页面: `src/routes/app/{feature}/index.svelte`
- 新建页面: `src/routes/app/{feature}/new.svelte`
- 编辑页面: `src/routes/app/{feature}/[id]/edit.svelte`
- 权限定义: `src/lib/navigation/app-nav.ts`
- 路由守卫: `src/routes/_module.svelte`

## 图标参考

常用 lucide-svelte 图标:

```typescript
import {
	Package,      // 产品
	ShoppingCart, // 订单
	Users,        // 客户
	LayoutDashboard, // 仪表盘
	Settings,     // 设置
	FileText,     // 文档
	BarChart,     // 图表
	Database,     // 数据库
	Truck,        // 物流
	Warehouse,    // 仓库
} from 'lucide-svelte';
```

## SQL 常用数据类型

| PostgreSQL | Rust (SQLx) | TypeScript | 用途 |
|------------|-------------|------------|------|
| `BIGSERIAL` | `i64` | `number` | 主键 ID |
| `VARCHAR(n)` | `String` | `string` | 短文本 |
| `TEXT` | `String` | `string` | 长文本 |
| `INTEGER` | `i32` | `number` | 整数 |
| `DECIMAL(p,s)` | `rust_decimal::Decimal` | `number` | 金额 |
| `BOOLEAN` | `bool` | `boolean` | 布尔值 |
| `TIMESTAMPTZ` | `DateTime<Utc>` | `string` | 时间戳 |
| `JSONB` | `serde_json::Value` | `any` | JSON |

## 权限更新 SQL

```sql
-- 添加单个权限
UPDATE users
SET permissions = jsonb_insert(permissions, '{999}', '"feature_key"')
WHERE username = 'admin' AND NOT permissions @> '["feature_key"]';

-- 设置多个权限
UPDATE users
SET permissions = '["dashboard", "orders", "products"]'::jsonb
WHERE username = 'user1';

-- 设置超级管理员
UPDATE users
SET permissions = '["*"]'::jsonb
WHERE username = 'admin';

-- 移除权限
UPDATE users
SET permissions = permissions - 'feature_key'
WHERE username = 'user1';
```

## 调试技巧

1. **后端日志**: `RUST_LOG=debug cargo run`
2. **SQLx 离线模式**: 如果编译慢,使用 `cargo sqlx prepare`
3. **浏览器 DevTools**: Network 面板查看 API 请求
4. **PostgreSQL 日志**: `docker-compose logs -f postgres`
5. **TypeScript 错误**: `pnpm check --watch`
