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
   - `list_*`: `GET /api/{resource}` - 列表查询
   - `get_*`: `GET /api/{resource}/:id` - 详情查询
   - `create_*`: `POST /api/{resource}` - 创建
   - `update_*`: `PUT /api/{resource}/:id` - 更新
   - `delete_*`: `DELETE /api/{resource}/:id` - 软删除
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

1. **添加 API 客户端** (`src/lib/api/client.ts`)
   - 定义 TypeScript 接口(对应后端 DTOs)
   - 实现 API 调用函数: `get*Api`, `create*Api`, `update*Api`, `delete*Api`
   - 使用 `apiRequest<T>()` 统一处理请求

2. **创建列表页面** (`src/routes/app/{feature}/index.svelte`)
   - 使用 `$state` 管理状态
   - `onMount` 时加载数据
   - 实现表格展示、编辑、删除操作
   - 使用 `messageBox` 显示错误和确认对话框
   - 添加"新建"按钮链接到表单页

3. **创建表单页面** (`src/routes/app/{feature}/new.svelte` 和 `{id}/edit.svelte`)
   - 使用 `$state` 绑定表单数据
   - HTML5 验证 + 后端验证
   - 提交成功后跳转回列表页
   - 添加"取消"按钮

### 第 4 步: 权限配置

1. **添加权限定义** (`src/lib/navigation/app-nav.ts`)
   - 在 `AppNavKey` 类型中添加新权限
   - 在 `allAppNavKeys` 数组中添加
   - 在 `appNavItems` 中添加导航菜单项(含图标)

2. **配置路由守卫** (`src/routes/_module.svelte`)
   - 在 `getRequiredPermission()` 函数中添加路径映射

3. **更新用户权限**
   ```sql
   UPDATE users
   SET permissions = jsonb_insert(permissions, '{999}', '"{feature_key}"')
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
- [ ] 注册路由到 Router
- [ ] 添加业务验证逻辑
- [ ] 编译通过无警告
- [ ] curl 测试所有端点

### 前端
- [ ] 定义 TypeScript 接口
- [ ] 实现 API 客户端函数
- [ ] 创建列表页面组件
- [ ] 创建新建/编辑表单
- [ ] 添加加载和错误状态处理
- [ ] 添加权限到 AppNavKey
- [ ] 配置路由守卫
- [ ] 更新导航菜单
- [ ] 更新用户权限(数据库)
- [ ] 测试所有功能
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
- 使用 Svelte 5 Runes API (`$state`, `$derived`, `$effect`)
- API 调用统一使用 `apiRequest()`
- 错误提示使用 `messageBox.toast`
- 确认对话框使用 `messageBox.confirm()`

### 权限系统
- 后端只验证 JWT 有效性
- 前端负责业务权限检查
- 路由守卫在 `_module.svelte` 中实现
- 菜单根据权限动态过滤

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

## 参考文档

完整示例和详细说明请参考:
- `DEVELOPMENT_GUIDE.md` - 完整开发指南
- `CLAUDE.md` - 项目架构说明
- `api-server/README.md` - API 服务器文档

## 工作流程建议

1. **使用 TodoWrite 工具**追踪进度
2. **逐层测试**: 每一层完成后立即测试
3. **类型优先**: 利用 Rust 和 TypeScript 的类型系统
4. **参考现有代码**: 查看 users 相关代码作为示例
5. **遵循约定**: 保持与现有代码风格一致

---

**注意**: 本 Skill 假设你已完成开发环境配置(PostgreSQL、Rust、Node.js、pnpm)。如需配置帮助,请参考项目 README.md。
