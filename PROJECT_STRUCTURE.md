# 项目结构说明

## 📁 目录结构

```
wholesale/
├── src/                          # 前端源代码
│   ├── routes/                   # SvelteKit 路由目录
│   │   ├── +layout.svelte       # 全局布局（错误处理、DevTools）
│   │   ├── +error.svelte        # 404 和错误页面
│   │   ├── +page.svelte         # 首页（重定向到登录）
│   │   ├── login/               # 登录页面
│   │   │   └── +page.svelte
│   │   └── app/                 # 应用主路由（需认证）
│   │       ├── +layout.svelte   # 应用布局（侧边栏）
│   │       ├── +layout.ts       # 路由守卫（权限检查）
│   │       ├── dashboard/       # 工作台
│   │       ├── products/        # 商品管理
│   │       ├── suppliers/       # 供应商管理
│   │       ├── inventory/       # 库存管理
│   │       ├── orders/          # 订单管理
│   │       ├── customers/       # 客户管理
│   │       ├── settings/        # 系统设置
│   │       └── supplier/        # 供应商子页面
│   │           ├── actions/
│   │           └── actions-adapter/
│   │
│   ├── lib/                     # 共享库和组件
│   │   ├── api/                 # API 客户端
│   │   │   └── client.ts       # 统一的 API 请求封装
│   │   ├── auth/                # 认证状态管理
│   │   │   └── auth.ts         # 登录状态 store
│   │   ├── components/          # UI 组件
│   │   │   ├── ui/             # shadcn-svelte 基础组件
│   │   │   ├── custom/         # 自定义业务组件
│   │   │   ├── app-sidebar/    # 侧边栏组件
│   │   │   ├── DevTools.svelte # 开发工具面板
│   │   │   └── MessageBox.svelte # 全局消息框
│   │   ├── layout/              # 布局组件
│   │   │   ├── MainLayout.svelte # 主布局（侧边栏+头部）
│   │   │   └── Header.svelte   # 页面头部
│   │   ├── navigation/          # 导航配置
│   │   │   └── app-nav.ts      # 权限和菜单定义
│   │   ├── types/               # TypeScript 类型定义
│   │   └── utils/               # 工具函数
│   │       ├── logger.ts        # 日志工具
│   │       ├── error-boundary.ts # 错误边界
│   │       └── message-box.ts  # 消息框工具
│   │
│   ├── app.html                 # SvelteKit HTML 模板
│   ├── App.css                  # 全局样式
│   ├── hooks.client.ts          # SvelteKit 客户端钩子
│   └── vite-env.d.ts            # Vite 类型声明
│
├── api-server/                  # 独立的 Rust API 服务器
│   ├── src/
│   │   ├── api/                # API 层
│   │   │   ├── routes/        # 路由处理器
│   │   │   │   ├── auth.rs
│   │   │   │   ├── suppliers.rs
│   │   │   │   ├── products.rs
│   │   │   │   └── ...
│   │   │   ├── middleware/    # 中间件
│   │   │   └── mod.rs
│   │   ├── db/                 # 数据库层
│   │   │   ├── models.rs      # 数据模型
│   │   │   └── repositories/  # 数据访问
│   │   ├── services/           # 业务逻辑
│   │   │   └── auth.rs        # JWT 认证服务
│   │   ├── dto/                # 数据传输对象
│   │   ├── config.rs           # 配置管理
│   │   ├── lib.rs              # 库入口（嵌入模式）
│   │   └── main.rs             # 独立运行入口
│   ├── migrations/             # SQLx 数据库迁移
│   └── Cargo.toml
│
├── src-tauri/                   # Tauri 桌面应用
│   ├── src/
│   │   ├── lib.rs              # 集成 API server
│   │   └── main.rs             # 应用入口
│   ├── icons/                  # 应用图标
│   ├── capabilities/           # Tauri 权限配置
│   ├── tauri.conf.json         # Tauri 配置
│   └── Cargo.toml
│
├── scripts/                     # 开发脚本
│   ├── dev.js                  # 统一开发服务器启动
│   ├── dev-api.sh
│   ├── dev-web.sh
│   └── dev-full.sh
│
├── .svelte-kit/                 # SvelteKit 生成的文件（不提交）
├── build/                       # 生产构建输出（不提交）
├── node_modules/                # 依赖（不提交）
├── target/                      # Rust 构建输出（不提交）
│
├── svelte.config.js             # SvelteKit 配置
├── vite.config.js               # Vite 配置
├── tsconfig.json                # TypeScript 配置
├── tailwind.config.js           # Tailwind CSS 配置
├── components.json              # shadcn-svelte 配置
├── package.json                 # 前端依赖
├── Cargo.toml                   # Rust 工作区
├── docker-compose.yml           # PostgreSQL 配置
├── .env.example                 # 环境变量示例
├── .gitignore
│
├── README.md                    # 项目说明
├── CLAUDE.md                    # Claude Code 开发指南
├── DEVELOPMENT_GUIDE.md         # 功能开发指南
└── PROJECT_STRUCTURE.md         # 本文件
```

## 🔍 快速定位指南

### 前端组件查找

#### 按功能查找：
- **页面组件**: `src/routes/app/{功能名}/+page.svelte`
- **UI 基础组件**: `src/lib/components/ui/{组件名}/`
- **自定义组件**: `src/lib/components/custom/{组件名}.svelte`
- **布局组件**: `src/lib/layout/{组件名}.svelte`

#### 按类型查找：
- **路由页面**: `src/routes/**/*+page.svelte`
- **布局文件**: `src/routes/**/*+layout.svelte`
- **路由守卫**: `src/routes/**/*+layout.ts`
- **API 客户端**: `src/lib/api/client.ts`
- **状态管理**: `src/lib/auth/auth.ts`
- **权限配置**: `src/lib/navigation/app-nav.ts`

### 后端代码查找

#### 按功能查找：
- **API 路由**: `api-server/src/api/routes/{功能名}.rs`
- **数据模型**: `api-server/src/db/models.rs`
- **数据访问**: `api-server/src/db/repositories/{功能名}.rs`
- **DTO**: `api-server/src/dto/{功能名}.rs`

#### 按层次查找：
- **API 层**: `api-server/src/api/`
- **业务逻辑**: `api-server/src/services/`
- **数据库层**: `api-server/src/db/`
- **数据迁移**: `api-server/migrations/*.sql`

## 📋 常用文件位置

### 配置文件
- **前端配置**: `vite.config.js`, `svelte.config.js`, `tsconfig.json`
- **后端配置**: `api-server/Cargo.toml`, `api-server/.env`
- **桌面应用**: `src-tauri/tauri.conf.json`
- **数据库**: `docker-compose.yml`

### 核心文件
- **全局布局**: `src/routes/+layout.svelte`
- **应用布局**: `src/routes/app/+layout.svelte`
- **路由守卫**: `src/routes/app/+layout.ts`
- **权限定义**: `src/lib/navigation/app-nav.ts`
- **API 客户端**: `src/lib/api/client.ts`
- **认证状态**: `src/lib/auth/auth.ts`

### 样式文件
- **全局样式**: `src/App.css`
- **Tailwind 配置**: `tailwind.config.js`
- **组件样式**: 各组件内部使用 Tailwind classes

## 🎯 路由规则

### SvelteKit 路由约定
- `+page.svelte` - 页面组件
- `+layout.svelte` - 布局组件
- `+layout.ts` - 布局加载函数（服务端/客户端逻辑）
- `+error.svelte` - 错误页面
- `+server.ts` - API 端点（本项目未使用，使用独立 Rust API）

### URL 映射
```
/                        → src/routes/+page.svelte (重定向到 /login)
/login                   → src/routes/login/+page.svelte
/app/dashboard           → src/routes/app/dashboard/+page.svelte
/app/products            → src/routes/app/products/+page.svelte
/app/suppliers           → src/routes/app/suppliers/+page.svelte
/app/inventory           → src/routes/app/inventory/+page.svelte
/app/orders              → src/routes/app/orders/+page.svelte
/app/customers           → src/routes/app/customers/+page.svelte
/app/settings            → src/routes/app/settings/+page.svelte
```

## 🔐 权限系统

### 权限定义位置
- **权限类型**: `src/lib/navigation/app-nav.ts` - `AppNavKey` 类型
- **菜单配置**: `src/lib/navigation/app-nav.ts` - `appNavItems` 数组
- **路由守卫**: `src/routes/app/+layout.ts` - `load` 函数

### 权限流程
1. 用户登录 → 后端返回权限列表
2. 前端存储到 `localStorage` 和 auth store
3. 路由守卫检查权限
4. 菜单根据权限过滤显示

## 🛠️ 开发工作流

### 添加新页面
1. 创建 `src/routes/app/{页面名}/+page.svelte`
2. 在 `src/lib/navigation/app-nav.ts` 添加权限和菜单项
3. 更新 `src/routes/app/+layout.ts` 的权限检查逻辑

### 添加新 API
1. 创建数据库迁移: `api-server/migrations/`
2. 定义模型: `api-server/src/db/models.rs`
3. 创建仓库: `api-server/src/db/repositories/{功能}.rs`
4. 定义 DTO: `api-server/src/dto/{功能}.rs`
5. 实现路由: `api-server/src/api/routes/{功能}.rs`
6. 注册路由: `api-server/src/api/mod.rs`
7. 添加前端客户端: `src/lib/api/client.ts`

### 添加新组件
- **shadcn-svelte**: `npx shadcn-svelte@latest add {component}`
- **自定义组件**: 创建在 `src/lib/components/custom/`

## 📦 构建输出

- **开发模式**: 代码在内存中，不产生文件
- **生产构建**: `build/` 目录（SvelteKit 静态输出）
- **Tauri 构建**: `src-tauri/target/release/bundle/`

## 🔗 相关文档

- **技术架构**: CLAUDE.md
- **开发指南**: DEVELOPMENT_GUIDE.md
- **部署指南**: DEPLOYMENT.md, NETWORK_DEPLOYMENT.md
- **API 文档**: api-server/README.md
