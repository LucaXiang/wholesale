# 开发脚本说明

本目录包含项目的开发脚本，提供灵活的开发模式选择。

## 📋 快速开始

### 方式 1: 使用 npm/pnpm 命令（推荐）

```bash
# 完整开发模式（API + Web，不使用 Tauri）
pnpm dev

# 仅启动前端 Vite 开发服务器
pnpm dev:web

# 仅启动后端 API 服务器
pnpm dev:api

# 启动完整 Tauri 桌面应用（内置 API + 原生功能）
pnpm dev:tauri
```

### 方式 2: 直接使用脚本

**跨平台 Node.js 脚本**（推荐，支持 Windows/macOS/Linux）:

```bash
# 完整开发模式
node scripts/dev.js full

# 仅前端
node scripts/dev.js web

# 仅后端
node scripts/dev.js api
```

**Shell 脚本**（仅 macOS/Linux）:

```bash
# 完整开发模式
./scripts/dev-full.sh

# 仅前端
./scripts/dev-web.sh

# 仅后端
./scripts/dev-api.sh
```

## 🎯 使用场景

### 场景 1: 前端 UI 开发（最快）

**需求**: 专注于前端 UI 开发，需要快速热重载

```bash
# 终端 1: 启动后端（一次性启动，保持运行）
pnpm dev:api

# 终端 2: 启动前端（频繁重启，快速迭代）
pnpm dev:web
```

**优势**:
- ✅ Vite HMR 极速热重载
- ✅ 无需重启整个 Tauri 应用
- ✅ 可以在浏览器中直接访问 `http://localhost:1420`
- ✅ 浏览器 DevTools 更方便调试

### 场景 2: 全栈开发

**需求**: 同时开发前后端

```bash
# 一条命令启动前后端
pnpm dev
```

**优势**:
- ✅ 一次性启动所有服务
- ✅ 统一的日志输出
- ✅ 同时监控前后端状态

### 场景 3: 后端 API 开发

**需求**: 专注于后端逻辑、数据库操作

```bash
# 仅启动后端
pnpm dev:api
```

**优势**:
- ✅ 快速重启后端
- ✅ 清晰的后端日志
- ✅ 可以用 curl、Postman 测试 API

### 场景 4: 桌面应用开发

**需求**: 测试原生功能、打包完整应用

```bash
# 启动 Tauri 桌面应用
pnpm dev:tauri
```

**优势**:
- ✅ 完整的桌面应用体验
- ✅ 可以测试原生 API（文件系统、通知等）
- ✅ 接近生产环境

## 🔧 脚本功能

### `dev.js` - 跨平台开发服务器

Node.js 脚本，支持 Windows、macOS、Linux。

**功能**:
- ✅ 自动检测数据库连接
- ✅ 自动加载环境变量（`.env`, `.env.local`）
- ✅ 彩色日志输出
- ✅ 自动等待 API 就绪
- ✅ Ctrl+C 优雅退出

**参数**:
- `full` - 同时启动 API 和 Web（默认）
- `api` - 仅启动 API
- `web` - 仅启动 Web

### `dev-api.sh` - 启动后端 API

Bash 脚本，仅 macOS/Linux。

**功能**:
- ✅ 检查 PostgreSQL 是否运行
- ✅ 询问是否启动 Docker Compose
- ✅ 加载 `.env` 配置
- ✅ 设置开发模式默认日志级别

### `dev-web.sh` - 启动前端 Vite

Bash 脚本，仅 macOS/Linux。

**功能**:
- ✅ 检查 API 服务器是否运行
- ✅ 询问是否继续（如果 API 未运行）
- ✅ 加载 `.env.local` 配置

### `dev-full.sh` - 完整开发模式

Bash 脚本，仅 macOS/Linux。

**功能**:
- ✅ 使用 `concurrently` 同时运行 API 和 Web
- ✅ 彩色日志前缀区分
- ✅ 任一进程退出时终止所有进程

## 📝 配置

### 后端配置 (`api-server/.env`)

```bash
DATABASE_URL=postgresql://crab_user:crab_password@localhost:5432/crab_wholesale
SERVER_HOST=127.0.0.1
SERVER_PORT=3000
JWT_SECRET=your-super-secret-jwt-key-change-this-in-production-min-32-chars
JWT_EXPIRATION=3153600000
RUST_LOG=info,api_server=debug,sqlx=warn,tower_http=debug
LOG_JSON=false
MAX_DB_CONNECTIONS=10
```

### 前端配置 (`.env.local`)

```bash
# 仅在浏览器模式需要（Tauri 会自动发现 API）
VITE_API_URL=http://localhost:3000/api
VITE_LOG_LEVEL=INFO
```

## 🐛 故障排查

### 问题: PostgreSQL 未运行

**错误信息**:
```
⚠️  PostgreSQL is not running on localhost:5432
```

**解决方案**:
```bash
# 启动 PostgreSQL
docker-compose up -d

# 或者脚本会询问是否启动
```

### 问题: API 服务器未运行

**错误信息**:
```
⚠️  API server is not running on http://localhost:3000
```

**解决方案**:
```bash
# 先启动 API 服务器
pnpm dev:api

# 然后再启动前端
pnpm dev:web
```

### 问题: 端口冲突

**错误信息**:
```
Error: Address already in use (os error 48)
```

**解决方案**:
```bash
# 查找占用端口的进程
lsof -i :3000  # 后端
lsof -i :1420  # 前端

# 杀死进程
kill -9 <PID>

# 或者修改端口
export SERVER_PORT=3001
pnpm dev:api
```

### 问题: concurrently 未安装

**错误信息**:
```
⚠️  'concurrently' is not installed
```

**解决方案**:
```bash
# 脚本会自动安装，或手动安装
npm install -g concurrently
```

## 💡 最佳实践

### 开发工作流程推荐

**日常前端开发**:
```bash
# 一次性启动后端（保持运行）
pnpm dev:api

# 在另一个终端启动前端（频繁重启）
pnpm dev:web
```

**调试后端 API**:
```bash
# 仅启动后端，使用 Postman/curl 测试
pnpm dev:api

# 或者启用详细日志
RUST_LOG=debug pnpm dev:api
```

**完整应用测试**:
```bash
# 测试桌面应用功能
pnpm dev:tauri
```

### 日志级别调整

**开发时启用详细日志**:
```bash
# 临时启用调试日志
RUST_LOG=debug pnpm dev:api

# 或修改 .env 文件
RUST_LOG=debug,api_server=trace,sqlx=debug
```

**生产模式日志**:
```bash
LOG_JSON=true RUST_LOG=info pnpm dev:api
```

## 🔗 相关资源

- 主文档: `../README.md`
- 开发指南: `../DEVELOPMENT_GUIDE.md`
- 基础设施文档: `../INFRASTRUCTURE.md`
- API 文档: `../api-server/README.md`

## 📚 命令速查表

| 命令 | 功能 | 使用场景 |
|------|------|----------|
| `pnpm dev` | API + Web 开发服务器 | 全栈开发 |
| `pnpm dev:web` | 仅前端 Vite 服务器 | 前端 UI 开发 |
| `pnpm dev:api` | 仅后端 API 服务器 | 后端/API 开发 |
| `pnpm dev:tauri` | Tauri 桌面应用 | 桌面功能测试 |
| `pnpm build` | 构建前端 | 准备部署 |
| `pnpm check` | TypeScript 类型检查 | 代码质量检查 |
| `pnpm lint` | ESLint 检查 | 代码规范检查 |
| `pnpm format` | 代码格式化 | 统一代码风格 |

## 🎨 开发体验优化

### 使用别名简化命令

在 `.bashrc`, `.zshrc` 或 Windows Terminal 配置中添加：

```bash
# 快捷别名
alias cw='cd ~/workspace/crab-wholsale'
alias cw:dev='cd ~/workspace/crab-wholsale && pnpm dev'
alias cw:api='cd ~/workspace/crab-wholsale && pnpm dev:api'
alias cw:web='cd ~/workspace/crab-wholsale && pnpm dev:web'
```

### VS Code 集成

在 `.vscode/tasks.json` 中配置任务：

```json
{
  "version": "2.0.0",
  "tasks": [
    {
      "label": "Dev: Full Stack",
      "type": "shell",
      "command": "pnpm dev",
      "problemMatcher": []
    },
    {
      "label": "Dev: API Only",
      "type": "shell",
      "command": "pnpm dev:api",
      "problemMatcher": []
    },
    {
      "label": "Dev: Web Only",
      "type": "shell",
      "command": "pnpm dev:web",
      "problemMatcher": []
    }
  ]
}
```

然后通过 `Ctrl+Shift+P` → `Tasks: Run Task` 快速启动。
