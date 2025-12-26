# Crab Wholesale - 批发管理系统

基于 Tauri + Svelte 5 + Rust Axum + PostgreSQL 的桌面应用程序，提供完整的认证和权限框架。

## 特性

### 前端
- ✅ Svelte 5（Runes API）
- ✅ SvelteKit 文件路由系统
- ✅ Tailwind CSS 4 + shadcn-svelte 组件
- ✅ RBAC 权限路由系统
- ✅ 响应式布局（侧边栏、面包屑）

### 后端（API Server）
- ✅ **独立可部署的 Rust API 模块**
- ✅ Axum 0.8 Web 框架
- ✅ PostgreSQL + SQLx（编译时类型检查）
- ✅ JWT 认证系统
- ✅ 通用 RBAC 权限框架
- ✅ RESTful API 设计
- ✅ 中间件（CORS、认证、日志）

### 桌面应用
- ✅ Tauri v2 桌面框架
- ✅ 嵌入式 API server（可选独立部署）
- ✅ 跨平台支持（Windows、macOS、Linux）

### 部署模式
- ✅ **单机模式**：Tauri 应用 + 嵌入式 API + 本地数据库
- ✅ **纯 Web 模式**：浏览器访问 + 远程 API Server
- ✅ **局域网多终端**：中心 API Server + 多设备访问（Web/Tauri）
- ✅ 动态 API 地址解析（自动端口冲突处理）
- ✅ 环境自适应（Tauri/浏览器自动检测）

## 快速开始

### 前置要求

- Node.js 18+
- pnpm
- Rust 1.70+
- Docker（用于 PostgreSQL）
- PostgreSQL Client（可选，用于数据库管理）

### 1. 克隆项目

```bash
git clone <repository-url>
cd crab-wholsale
```

### 2. 安装依赖

```bash
# 安装前端依赖
pnpm install
```

### 3. 启动 PostgreSQL

```bash
# 使用 Docker Compose
docker-compose up -d

# 等待数据库启动
docker-compose ps
```

### 4. 配置环境变量

```bash
# 复制示例配置
cp .env.example .env

# 编辑 .env 文件（可选，默认配置已可用）
```

### 5. 运行数据库迁移

```bash
cd api-server
DATABASE_URL=postgresql://crab_user:crab_password@localhost:5432/crab_wholesale sqlx migrate run
cd ..
```

### 6. 启动应用

#### 🎯 推荐：快速 Web 开发模式

```bash
# 完整开发模式（API + Web 前端）
pnpm dev

# 或分别启动（更灵活）
pnpm dev:api    # 终端 1: 启动后端
pnpm dev:web    # 终端 2: 启动前端（Vite HMR 极快）
```

#### 🖥️ Tauri 桌面应用开发

```bash
# 启动完整桌面应用（内置 API + 原生功能）
pnpm dev:tauri
```

#### 🔧 独立运行 API Server

```bash
# 仅运行 API Server
cd api-server
cargo run

# 在另一个终端运行前端
cd ..
pnpm dev
```

### 7. 登录

- 打开应用或访问 http://localhost:1420
- 使用默认账号登录：
  - **用户名**: `admin`
  - **密码**: `admin123`

## 项目结构

```
crab-wholsale/
├── api-server/              # 独立 API 服务器（可导出部署）
│   ├── src/
│   │   ├── api/            # API 层（routes, middleware）
│   │   ├── db/             # 数据库层（models, repositories）
│   │   ├── services/       # 业务逻辑层（auth, etc.）
│   │   ├── dto/            # 数据传输对象
│   │   ├── config.rs       # 配置管理
│   │   ├── lib.rs          # Library 入口（嵌入模式）
│   │   └── main.rs         # 独立运行入口
│   ├── migrations/         # SQLx 数据库迁移
│   ├── Cargo.toml
│   └── README.md
│
├── src-tauri/              # Tauri 桌面应用
│   ├── src/
│   │   ├── lib.rs          # Tauri 主入口，集成 API server
│   │   └── main.rs
│   └── Cargo.toml
│
├── src/                    # Svelte 前端
│   ├── lib/
│   │   ├── api/           # API 客户端
│   │   ├── auth/          # 认证状态管理
│   │   ├── components/    # UI 组件
│   │   ├── layout/        # 布局组件
│   │   ├── navigation/    # 导航配置
│   │   └── utils/         # 工具函数
│   ├── routes/            # Routify 路由
│   │   ├── app/          # 应用页面
│   │   ├── login.svelte  # 登录页面
│   │   └── _module.svelte # 路由守卫
│   ├── App.svelte
│   └── main.ts
│
├── Cargo.toml              # Workspace root
├── docker-compose.yml      # PostgreSQL 配置
├── package.json
├── .env.example
└── README.md
```

## 开发命令

### 前端

```bash
pnpm dev              # 启动前端开发服务器
pnpm build            # 构建前端
pnpm check            # 类型检查
pnpm lint             # 代码检查
pnpm format           # 代码格式化
```

### Tauri

```bash
pnpm tauri dev        # 启动 Tauri 开发模式
pnpm tauri build      # 构建生产版本
```

### API Server

```bash
cd api-server
cargo run             # 运行 API server
cargo build           # 构建
cargo test            # 运行测试
```

### 数据库

```bash
cd api-server

# 创建新迁移
sqlx migrate add migration_name

# 运行迁移
DATABASE_URL=postgresql://crab_user:crab_password@localhost:5432/crab_wholesale sqlx migrate run

# 回滚迁移
sqlx migrate revert
```

## API 文档

API server 提供以下端点：

### 认证

- `POST /api/auth/login` - 用户登录
- `GET /api/auth/me` - 获取当前用户信息（需要认证）

### 健康检查

- `GET /api/health` - 服务健康状态

详细 API 文档请参考：[api-server/README.md](api-server/README.md)

## 权限系统

应用使用**统一的 RBAC 权限系统**，前后端完全一致：

### 权限格式标准

- **格式**: `resource:action` (如 `products:read`, `categories:create`)
- **通配符**: `resource:*` 表示该资源的所有操作 (如 `products:*`)
- **超级管理员**: `*` 拥有所有权限

### 权限检查机制

支持**三层检查**：
1. **超级管理员** (`*`) - 拥有所有权限
2. **精确匹配** - `products:read` 精确匹配 `products:read`
3. **资源通配符** - `products:*` 可以匹配 `products:read`, `products:create` 等

### 后端权限保护

```rust
// 每个 API 处理器开头检查权限
check_permission(&claims, "products:read")?;
```

### 前端权限控制

- **路由守卫**: 自动检查 `resource:read` 权限
- **菜单过滤**: 根据权限动态显示导航菜单
- **UI 控制**: 使用 `hasPermission()` 函数控制按钮/功能

### 权限示例

```json
// 普通用户 - 只读权限
["products:read", "suppliers:read", "customers:read"]

// 部门管理员 - 部分资源全权限
["products:*", "categories:*", "suppliers:read"]

// 超级管理员 - 所有权限
["*"]
```

详细说明请参考 [CLAUDE.md - 权限系统](CLAUDE.md#rbac-permission-system)。

## 部署

### 部署模式文档

- 📘 [单机和 Web 部署](DEPLOYMENT.md) - Tauri 桌面应用和纯 Web 客户端
- 📘 [局域网多终端部署](NETWORK_DEPLOYMENT.md) - 中心化 API + 多设备访问

### 桌面应用

```bash
# 构建桌面应用
pnpm tauri build

# 输出在 src-tauri/target/release/bundle/
```

### 独立 API Server

```bash
cd api-server

# 构建 release 版本
cargo build --release

# 运行
./target/release/api-server

# 需要配置环境变量
export DATABASE_URL=postgresql://user:password@host:5432/dbname
export JWT_SECRET=your-secret-key
export SERVER_PORT=3000

# 局域网访问：绑定到 0.0.0.0
export SERVER_HOST=0.0.0.0
```

### 局域网多终端（快速配置）

```bash
# 服务器端
cd api-server
cp .env.lan.example .env
# 编辑 .env 配置 SERVER_HOST=0.0.0.0
cargo run --release

# 客户端（浏览器）
VITE_API_URL=http://服务器IP:3000/api pnpm dev
```

详见：[局域网部署指南](NETWORK_DEPLOYMENT.md)

## 开发指南

### 添加新功能

📘 **[功能开发完整指南](DEVELOPMENT_GUIDE.md)** - 从数据库到前端的完整开发流程

以**产品管理 (Products)** 为完整示例，涵盖：
- ✅ 数据库迁移（创建表、索引、触发器）
- ✅ 后端实现（Model、Repository、DTO、Routes）
- ✅ 前端集成（API 客户端、页面、组件）
- ✅ 权限配置（路由守卫、导航菜单）
- ✅ 测试验证（API 测试、功能测试）
- ✅ 常见问题和进阶主题

### 项目文档

- 📘 [PROJECT_STRUCTURE.md](PROJECT_STRUCTURE.md) - 项目结构说明（快速定位组件）
- 📘 [CLAUDE.md](CLAUDE.md) - Claude Code 工作指南（技术架构说明）
- 📘 [DEVELOPMENT_GUIDE.md](DEVELOPMENT_GUIDE.md) - 功能开发完整指南
- 📘 [DEPLOYMENT.md](DEPLOYMENT.md) - 单机和 Web 部署指南
- 📘 [NETWORK_DEPLOYMENT.md](NETWORK_DEPLOYMENT.md) - 局域网多终端部署
- 📘 [api-server/README.md](api-server/README.md) - API Server 文档

## 技术栈

- **前端**: Svelte 5, SvelteKit, Tailwind CSS 4, shadcn-svelte
- **后端**: Rust, Axum 0.8, SQLx 0.8, PostgreSQL 16
- **桌面**: Tauri v2
- **认证**: JWT (jsonwebtoken), bcrypt
- **工具**: pnpm, Docker, Vite 7

## IDE 推荐

- [VS Code](https://code.visualstudio.com/)
- 扩展：
  - Svelte for VS Code
  - Tauri
  - rust-analyzer
  - Prettier
  - ESLint

## 贡献

欢迎提交 Issue 和 Pull Request！

## License

MIT

## 📋 开发模式对比

| 模式 | 命令 | 适用场景 | 优势 |
|------|------|----------|------|
| **快速 Web 开发** | `pnpm dev:web` | 前端 UI 开发 | ⚡ Vite HMR 极速、浏览器 DevTools |
| **API 开发** | `pnpm dev:api` | 后端逻辑开发 | 🔧 快速重启、清晰日志 |
| **全栈开发** | `pnpm dev` | 前后端同步开发 | 🚀 一键启动全部服务 |
| **桌面应用** | `pnpm dev:tauri` | 测试原生功能 | 🖥️ 完整桌面体验 |

> 💡 **新手建议**: 
> - 第一次运行？查看 [快速开始指南](./QUICK_START.md)
> - 日常开发？使用 `pnpm dev:web`，HMR 热重载速度最快
> - 了解所有开发模式？查看 [脚本说明](./scripts/README.md)

## 🛠️ 开发工具

### 前端 DevTools

开发模式下按 `Ctrl+Shift+D` 或点击右下角 🛠️ 图标打开开发面板：

- **日志查看器** - 查看、刷新、导出前端日志
- **认证信息** - 查看登录状态、权限、Token
- **性能监控** - 内存使用、环境变量

### VS Code 任务

按 `Ctrl+Shift+P` → `Tasks: Run Task` 快速启动：

- 🚀 Dev: Full Stack (API + Web)
- 🌐 Dev: Web Only (Vite)
- 🔧 Dev: API Only (Rust)
- 🖥️ Dev: Tauri Desktop
- 🐳 Start/Stop PostgreSQL

详见 [.vscode/tasks.json](./.vscode/tasks.json)

