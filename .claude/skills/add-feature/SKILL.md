---
name: add-feature
description: 引导开发者完成新功能的完整开发流程,从数据库迁移到前端集成,包括权限配置和测试。适用于添加任何需要数据库、后端 API 和前端页面的业务功能。
---

# 新功能开发助手

本 Skill 基于项目的 DEVELOPMENT_GUIDE.md,帮助你按照标准流程快速添加新功能。

## 开发流程

遵循 5 个步骤完成功能开发:

```
数据库层 → 后端 API → 前端集成 → 权限配置 → 测试验证
```

## 使用方式

当用户请求添加新功能时(例如:"添加产品管理功能"、"实现订单系统"等),按以下步骤引导:

### 第 1 步: 数据库层

1. **创建迁移文件**
   ```bash
   cd api-server
   sqlx migrate add create_{feature_name}
   ```

2. **编写迁移 SQL** (`api-server/migrations/YYYYMMDDHHMMSS_*.sql`)
   - 使用 `BIGSERIAL` 作为主键
   - 添加 `is_active BOOLEAN DEFAULT true` 实现软删除
   - 添加 `created_at` 和 `updated_at` 时间戳
   - 为常用查询字段添加索引
   - 使用 `DECIMAL(10, 2)` 存储金额
   - 添加 `update_updated_at_column()` 触发器自动更新时间戳

3. **运行迁移**
   ```bash
   DATABASE_URL=postgresql://crab_user:crab_password@localhost:5432/crab_wholesale sqlx migrate run
   ```

4. **验证表结构**
   ```bash
   psql $DATABASE_URL -c "\d {table_name}"
   ```

### 第 2 步: 后端 API 实现

1. **添加 Model** (`api-server/src/db/models.rs`)
   - 使用 `#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]`
   - 可选字段使用 `Option<T>`
   - 金额字段使用 `rust_decimal::Decimal`

2. **创建 Repository** (`api-server/src/db/repositories/{feature}.rs`)
   - 实现 CRUD 方法: `find_all`, `find_by_id`, `create`, `update`, `delete`
   - 使用 `sqlx::query_as!` 宏确保编译时类型检查
   - 软删除: `UPDATE SET is_active = false`
   - 使用 `RETURNING *` 返回完整记录
   - 在 `api-server/src/db/repositories/mod.rs` 中导出

3. **创建 DTOs** (`api-server/src/dto/{feature}.rs`)
   - `CreateRequest`: 接收客户端创建请求
   - `UpdateRequest`: 接收客户端更新请求
   - `Response`: 返回给客户端(可隐藏敏感字段)
   - 实现 `From<Model> for Response` 转换
   - 在 `api-server/src/dto/mod.rs` 中导出

4. **实现 Routes** (`api-server/src/api/routes/{feature}.rs`)
   - 导入权限检查依赖:
     ```rust
     use crate::api::middleware::auth::check_permission;
     use crate::dto::Claims;
     use axum::Extension;
     ```
   - `list_*`: `GET /api/{resource}` - 列表查询
     - 添加 `Extension(claims): Extension<Claims>` 参数
     - 添加权限检查: `check_permission(&claims, "{resource}:read")?;`
   - `get_*`: `GET /api/{resource}/:id` - 详情查询
     - 添加权限检查: `check_permission(&claims, "{resource}:read")?;`
   - `create_*`: `POST /api/{resource}` - 创建
     - 添加权限检查: `check_permission(&claims, "{resource}:create")?;`
   - `update_*`: `PUT /api/{resource}/:id` - 更新
     - 添加权限检查: `check_permission(&claims, "{resource}:update")?;`
   - `delete_*`: `DELETE /api/{resource}/:id` - 软删除
     - 添加权限检查: `check_permission(&claims, "{resource}:delete")?;`
   - 添加业务验证(如唯一性检查)
   - 在 `api-server/src/api/routes/mod.rs` 中导出

5. **注册路由** (`api-server/src/api/mod.rs`)
   - 在 `protected_routes` 中添加路由(需要 JWT 认证)
   - 使用 RESTful 设计

6. **编译检查**
   ```bash
   cd api-server
   cargo build
   ```

### 第 3 步: 前端集成

#### 1. 添加 Schema 定义 (`src/lib/api/schemas.ts`)

定义 Zod schemas 用于类型验证和表单：

```typescript
import { z } from "zod";

// 响应 Schema
export const {feature}Schema = z.object({
  id: z.number(),
  name: z.string(),
  // ... 其他字段
  isActive: z.boolean(),
  createdAt: z.string(),
  updatedAt: z.string(),
});

export type {Feature} = z.infer<typeof {feature}Schema>;

// 创建请求 Schema
export const create{Feature}Schema = z.object({
  name: z.string().min(1, "名称不能为空").max(100, "名称过长"),
  // ... 其他字段
});

export type Create{Feature}Request = z.infer<typeof create{Feature}Schema>;

// 更新请求 Schema
export const update{Feature}Schema = create{Feature}Schema.partial();
export type Update{Feature}Request = z.infer<typeof update{Feature}Schema>;
```

#### 2. 添加 API 客户端 (`src/lib/api/client.ts`)

```typescript
// 列表查询
export async function get{Features}Api(): Promise<{Feature}[]> {
  return apiRequest<{Feature}[]>("/api/{features}");
}

// 详情查询
export async function get{Feature}Api(id: number): Promise<{Feature}> {
  return apiRequest<{Feature}>(`/api/{features}/${id}`);
}

// 创建
export async function create{Feature}Api(data: Create{Feature}Request): Promise<{Feature}> {
  return apiRequest<{Feature}>("/api/{features}", {
    method: "POST",
    body: JSON.stringify(data),
  });
}

// 更新
export async function update{Feature}Api(id: number, data: Update{Feature}Request): Promise<{Feature}> {
  return apiRequest<{Feature}>(`/api/{features}/${id}`, {
    method: "PUT",
    body: JSON.stringify(data),
  });
}

// 删除
export async function delete{Feature}Api(id: number): Promise<void> {
  return apiRequest<void>(`/api/{features}/${id}`, {
    method: "DELETE",
  });
}

// 批量删除 (可选)
export async function delete{Features}BulkApi(ids: number[]): Promise<void> {
  return apiRequest<void>("/api/{features}", {
    method: "DELETE",
    body: JSON.stringify({ ids }),
  });
}
```

#### 3. 创建页面配置 (`src/routes/app/{features}/page-config.ts`)

使用新的 CRUD 页面抽象：

```typescript
import type { CrudPageConfig } from "$lib/types/form";
import type { {Feature}, Create{Feature}Request, Update{Feature}Request } from "$lib/api/schemas";
import { create{Feature}Schema, update{Feature}Schema } from "$lib/api/schemas";
import {
  get{Features}Api,
  create{Feature}Api,
  update{Feature}Api,
  delete{Feature}Api,
  delete{Features}BulkApi,
} from "$lib/api/client";

export const {feature}PageConfig: CrudPageConfig<{Feature}, Create{Feature}Request, Update{Feature}Request> = {
  title: "{功能名称}管理",

  // 列定义
  columns: [
    { key: "id", header: "ID", type: "number", sortable: true },
    { key: "name", header: "名称", type: "string", sortable: true },
    // ... 其他列
    { key: "isActive", header: "状态", type: "boolean", sortable: true },
  ],

  // 表单字段定义
  formFields: [
    {
      name: "name",
      label: "名称",
      type: "text",
      required: true,
      placeholder: "请输入名称"
    },
    // ... 其他字段
  ],

  // API 操作
  operations: {
    list: get{Features}Api,
    create: create{Feature}Api,
    update: update{Feature}Api,
    delete: delete{Feature}Api,
    deleteBulk: delete{Features}BulkApi,
  },

  // Schema 验证
  schemas: {
    create: create{Feature}Schema,
    update: update{Feature}Schema,
  },

  // 可选配置
  options: {
    enableSearch: true,
    enableBulkDelete: true,
    enableExport: true,
    pageSize: 20,
  },
};
```

#### 4. 创建页面组件 (`src/routes/app/{features}/+page.svelte`)

```svelte
<script lang="ts">
  import CrudPage from "$lib/components/custom/crud-page.svelte";
  import { {feature}PageConfig } from "./page-config";
</script>

<CrudPage config={{feature}PageConfig} />
```

**就这么简单！**CRUD 页面抽象会自动处理：
- ✅ 数据表格展示（分页、排序、搜索）
- ✅ 新建/编辑对话框
- ✅ 删除确认
- ✅ 批量删除
- ✅ CSV 导出/导入
- ✅ 加载状态
- ✅ 错误处理
- ✅ 响应式设计

### 第 4 步: 权限配置

#### 权限标准

项目使用统一的权限格式: `resource:action`

- **格式**: `{resource}:read`, `{resource}:create`, `{resource}:update`, `{resource}:delete`
- **通配符**: `{resource}:*` 表示该资源的所有操作
- **超级管理员**: `*` 拥有所有权限

**权限检查支持三层匹配**:
1. 超级管理员 (`*`)
2. 精确匹配 (如 `products:read`)
3. 资源通配符 (如 `products:*` 匹配 `products:read`)

#### 配置步骤

1. **添加权限定义** (`src/lib/navigation/app-nav.ts`)
   - 在 `AppNavKey` 类型中添加新资源名称 (如 `"orders"`)
   - 在 `allAppNavKeys` 数组中添加
   - 在 `appNavItems` 中添加导航菜单项(含图标)

2. **路由守卫自动生效** (`src/routes/app/+layout.ts`)
   - 路由守卫会自动检查 `{resource}:read` 权限
   - 例如: `/app/orders` 需要 `orders:read` 权限
   - 无需手动配置

3. **更新用户权限**

   **方式 1: 精确权限** (推荐用于普通用户)
   ```sql
   UPDATE users
   SET permissions = '["orders:read", "orders:create"]'::jsonb
   WHERE username = 'user1';
   ```

   **方式 2: 资源通配符** (推荐用于部门管理员)
   ```sql
   UPDATE users
   SET permissions = '["orders:*", "products:read"]'::jsonb
   WHERE username = 'manager';
   ```

   **方式 3: 超级管理员**
   ```sql
   UPDATE users
   SET permissions = '["*"]'::jsonb
   WHERE username = 'admin';
   ```

### 第 5 步: 测试验证

1. **后端 API 测试**
   ```bash
   # 获取 Token
   TOKEN=$(curl -s -X POST http://localhost:3000/api/auth/login \
     -H "Content-Type: application/json" \
     -d '{"username":"admin","password":"admin123"}' | jq -r '.token')

   # 测试 CRUD 操作
   curl -H "Authorization: Bearer $TOKEN" http://localhost:3000/api/{resource}
   ```

2. **前端功能测试**
   ```bash
   pnpm tauri dev
   ```
   - 登录系统
   - 访问新功能页面
   - 测试所有操作: 列表、创建、编辑、删除
   - 测试权限控制

## 开发检查清单

### 后端
- [ ] 创建并运行数据库迁移
- [ ] 验证表结构和索引
- [ ] 添加 Model 定义
- [ ] 实现 Repository CRUD 方法
- [ ] 创建 Request/Response DTOs
- [ ] 实现 API Routes handlers
- [ ] **添加权限检查到所有处理器** (read/create/update/delete)
- [ ] 注册路由到 Router
- [ ] 添加业务验证逻辑
- [ ] 编译通过无警告
- [ ] curl 测试所有端点 (包括权限检查)

### 前端
- [ ] 在 `src/lib/api/schemas.ts` 中定义 Zod schemas
- [ ] 在 `src/lib/api/client.ts` 中实现 API 函数
- [ ] 创建 `page-config.ts` 配置文件
- [ ] 创建 `+page.svelte` 使用 `CrudPage` 组件
- [ ] 添加资源名称到 AppNavKey 类型
- [ ] 在 `app-nav.ts` 中添加导航菜单项
- [ ] 在 `nav-main.svelte` 中添加图标映射
- [ ] 更新用户权限(数据库, 使用 `resource:action` 格式)
- [ ] 测试 CRUD 功能 (创建、读取、更新、删除)
- [ ] 测试权限控制 (页面访问、API 调用)
- [ ] 测试高级功能 (搜索、排序、批量删除、导出)
- [ ] TypeScript 类型检查通过

## 关键要点

### 数据库设计
- 主键使用 `BIGSERIAL`
- 软删除使用 `is_active` 字段
- 时间戳字段自动更新
- 为常查询字段添加索引
- 金额使用 `DECIMAL` 而非 `FLOAT`

### 后端开发
- 使用 `sqlx::query_as!` 获得编译时检查
- Repository 层只负责数据访问
- Routes 层处理业务逻辑和验证
- 所有端点都在 `protected_routes` 下需要认证

### 前端开发
- **CRUD 抽象**: 使用 `CrudPage` 组件和 `page-config.ts` 配置驱动开发
- **Schema 驱动**: Zod schemas 用于类型安全和表单验证
- **Svelte 5**: 使用 Runes API (`$state`, `$derived`, `$effect`)
- **API 客户端**: 统一使用 `apiRequest()` 处理请求
- **用户反馈**:
  - 成功/错误提示使用 `messageBox.toast`
  - 确认对话框使用 `messageBox.confirm()`
- **内置功能**:
  - 表格分页、排序、搜索
  - 批量操作 (选择、删除)
  - CSV 导出/导入
  - 响应式设计
  - 加载状态和错误处理

### 权限系统
- **统一格式**: `resource:action` (如 `products:read`, `categories:*`)
- **后端**: 每个 API 处理器开头调用 `check_permission(&claims, "resource:action")?`
- **前端**: 路由守卫自动检查 `resource:read` 权限
- **三层检查**: 支持超级管理员 (`*`)、精确匹配、资源通配符 (`resource:*`)
- **菜单过滤**: 根据 `resource:read` 权限动态显示

## 常见问题

**Q: SQLx 编译错误找不到表?**
- 确保数据库运行中且已执行迁移
- 检查 `DATABASE_URL` 环境变量
- 运行 `psql $DATABASE_URL -c "\dt"` 验证

**Q: 如何处理关联数据?**
- 使用 JOIN 查询
- 定义组合结构体并使用 `#[sqlx(flatten)]`

**Q: 如何添加事务?**
- 使用 `pool.begin()` 创建事务
- 在 `&mut tx` 上执行查询
- 调用 `tx.commit()` 提交

**Q: 前端如何处理 Decimal?**
- TypeScript 使用 `number` 类型
- 显示时使用 `.toFixed(2)` 格式化

**Q: 如何自定义表格列显示?**
- 在 `page-config.ts` 的 `columns` 中配置 `render` 函数
- 支持自定义渲染逻辑 (如格式化日期、金额等)

**Q: 如何添加自定义表单字段?**
- 在 `formFields` 中配置字段类型: `text`, `number`, `select`, `date`, `textarea`, `checkbox`
- 支持条件显示、验证规则、选项列表等

**Q: 如何禁用某些功能?**
- 在 `page-config.ts` 的 `options` 中设置:
  - `enableSearch: false` - 禁用搜索
  - `enableBulkDelete: false` - 禁用批量删除
  - `enableExport: false` - 禁用导出

## 参考实现

### 完整示例：Suppliers (供应商管理)

**推荐参考 suppliers 功能的实现，它是最新的标准实现：**

#### 后端实现
- **迁移**: `api-server/migrations/*_create_suppliers_table.sql`
- **Model**: `api-server/src/db/models.rs` (Supplier struct)
- **Repository**: `api-server/src/db/repositories/suppliers.rs`
- **DTOs**: `api-server/src/dto/suppliers.rs`
- **Routes**: `api-server/src/api/routes/suppliers.rs` (含权限检查)

#### 前端实现
- **Schema**: `src/lib/api/schemas.ts` (supplierSchema, createSupplierSchema)
- **API**: `src/lib/api/client.ts` (getSuppliersApi, createSupplierApi 等)
- **配置**: `src/routes/app/suppliers/page-config.ts` (使用 CrudPageConfig)
- **页面**: `src/routes/app/suppliers/+page.svelte` (5 行代码!)

**关键特性**:
- ✅ 完整的 CRUD 操作
- ✅ 批量删除
- ✅ CSV 导出/导入
- ✅ 细粒度权限检查 (suppliers:read/create/update/delete)
- ✅ Zod schema 验证
- ✅ 配置驱动的 UI

### 其他参考

完整文档：
- `DEVELOPMENT_GUIDE.md` - 完整开发指南
- `CLAUDE.md` - 项目架构和权限系统说明
- `api-server/README.md` - API 服务器文档

## 工作流程建议

1. **使用 TodoWrite 工具**追踪进度，确保不遗漏任何步骤
2. **逐层测试**: 每一层完成后立即测试 (数据库 → API → 前端)
3. **类型优先**: 利用 Rust 和 TypeScript 的类型系统捕获错误
4. **参考现有代码**: **优先参考 suppliers 实现**，它是最新的标准
5. **遵循约定**: 保持与现有代码风格一致
6. **Schema 驱动**: 先定义 Zod schemas，再实现功能
7. **配置优先**: 使用 `page-config.ts` 而非手写页面组件

## 开发效率提升

使用新的抽象化架构，开发效率显著提升：

| 步骤 | 传统方式 | 当前方式 | 时间节省 |
|------|---------|---------|---------|
| 前端页面 | 编写 200+ 行组件代码 | 5 行代码 + 配置文件 | ~80% |
| 表单验证 | 手写验证逻辑 | Zod schema 自动验证 | ~70% |
| 权限检查 | 手动添加各处检查 | 统一 check_permission | ~60% |
| CRUD 功能 | 重复编写增删改查 | CrudPage 组件内置 | ~90% |

**总体**: 新功能开发时间从 **2-3 天** 缩短至 **2-4 小时** ⚡️

---

**注意**: 本 Skill 假设你已完成开发环境配置(PostgreSQL、Rust、Node.js、pnpm)。如需配置帮助,请参考项目 README.md。
