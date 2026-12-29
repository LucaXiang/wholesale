# 开发脚本系统更新日志

> 本文保留早期架构和开发背景。当前命令、数据库结构与认证约定请以[项目说明](../README.md)、[升级说明](UPGRADE.md)及 [API 文档](../api-server/README.md)为准。

## 2025-01-15 - 快速开发模式系统

### 📝 概述

添加了完整的快速开发模式脚本系统，提供灵活的开发方式选择，大幅提升开发体验。

### ✨ 新增功能

#### 1. 跨平台开发脚本

**文件**: `scripts/dev.js`

- ✅ Node.js 实现，支持 Windows/macOS/Linux
- ✅ 三种运行模式：`full`（完整）、`api`（仅后端）、`web`（仅前端）
- ✅ 彩色日志输出，区分 API 和 Web
- ✅ 自动检测并等待服务就绪
- ✅ 优雅的 Ctrl+C 退出处理

**使用方法**:
```bash
node scripts/dev.js full   # 完整模式
node scripts/dev.js api    # 仅 API
node scripts/dev.js web    # 仅 Web
```

#### 2. Shell 脚本（macOS/Linux）

**文件**:
- `scripts/dev-api.sh` - 启动后端 API
- `scripts/dev-web.sh` - 启动前端 Vite
- `scripts/dev-full.sh` - 同时启动两者

**功能**:
- ✅ 自动检测 PostgreSQL 是否运行
- ✅ 询问是否启动 Docker Compose
- ✅ 检查 API 健康状态
- ✅ 交互式错误处理
- ✅ 详细的启动信息和配置显示

**使用方法**:
```bash
./scripts/dev-api.sh    # 启动 API
./scripts/dev-web.sh    # 启动 Web
./scripts/dev-full.sh   # 完整模式
```

#### 3. npm/pnpm 快捷命令

**package.json 更新**:

```json
{
  "scripts": {
    "dev": "node scripts/dev.js full",      // 完整开发模式
    "dev:web": "node scripts/dev.js web",   // 仅前端
    "dev:api": "node scripts/dev.js api",   // 仅后端
    "dev:tauri": "tauri dev"                 // Tauri 桌面应用
  }
}
```

**使用方法**:
```bash
pnpm dev        # 完整开发（API + Web）
pnpm dev:web    # 仅前端 Vite
pnpm dev:api    # 仅后端 API
pnpm dev:tauri  # Tauri 桌面
```

#### 4. VS Code 任务集成

**文件**: `.vscode/tasks.json`

预配置的 VS Code 任务：

- 🚀 Dev: Full Stack (API + Web)
- 🌐 Dev: Web Only (Vite)
- 🔧 Dev: API Only (Rust)
- 🖥️ Dev: Tauri Desktop
- 🐳 Start PostgreSQL
- 🛑 Stop PostgreSQL
- 🔍 TypeScript Check
- 📝 Format Code

**使用方法**:
1. 按 `Ctrl+Shift+P`
2. 输入 `Tasks: Run Task`
3. 选择要运行的任务

#### 5. 完整文档

**新增文档**:

1. **`scripts/README.md`** - 脚本使用说明
   - 详细的使用指南
   - 各种场景的最佳实践
   - 故障排查指南
   - 配置说明

2. **`QUICK_START.md`** - 快速开始指南
   - 从零开始的完整步骤
   - 常见问题解答
   - 开发工作流程建议
   - 命令速查表

3. **`README.md` 更新**
   - 添加开发模式对比表
   - 更新启动命令
   - 添加开发工具说明

### 🎯 使用场景

#### 场景 1: 前端 UI 开发（最常用）

```bash
# 终端 1: 启动后端（一次性，保持运行）
pnpm dev:api

# 终端 2: 启动前端（频繁重启）
pnpm dev:web
```

**优势**: Vite HMR 极速热重载，浏览器 DevTools 方便调试

#### 场景 2: 后端 API 开发

```bash
# 仅启动后端
pnpm dev:api

# 使用 curl/Postman 测试 API
curl http://localhost:3000/api/health
```

**优势**: 快速重启，清晰的后端日志

#### 场景 3: 全栈同步开发

```bash
# 一键启动所有服务
pnpm dev
```

**优势**: 统一的日志输出，同时监控前后端

#### 场景 4: 桌面应用开发

```bash
# 启动 Tauri 桌面应用
pnpm dev:tauri
```

**优势**: 测试原生功能，接近生产环境

### 📊 性能对比

| 模式 | 启动时间 | HMR 速度 | 适用场景 |
|------|----------|----------|----------|
| `pnpm dev:web` | ~2s | ⚡ 极快 (< 100ms) | UI 开发 |
| `pnpm dev:api` | ~5s | N/A | API 开发 |
| `pnpm dev` | ~7s | ⚡ 极快 | 全栈开发 |
| `pnpm dev:tauri` | ~15s | 🐌 较慢 (2-5s) | 桌面功能 |

### 🔧 技术实现

#### Node.js 脚本特性

- **跨平台兼容**: 使用 Node.js 原生 API
- **进程管理**: `child_process.spawn` 管理子进程
- **彩色输出**: ANSI 转义码实现彩色日志
- **健康检查**: HTTP 请求检测 API 就绪状态
- **优雅退出**: SIGINT 信号处理，清理所有子进程

#### Shell 脚本特性

- **交互式**: 询问用户是否启动依赖服务
- **健康检查**: `pg_isready` 检测数据库，`curl` 检测 API
- **环境变量**: 自动加载 `.env` 文件
- **错误处理**: `set -e` 遇错即停

### 📚 文档结构

```
crab-wholsale/
├── scripts/
│   ├── README.md           # 脚本使用说明（完整）
│   ├── dev.js              # 跨平台 Node.js 脚本
│   ├── dev-api.sh          # Shell: 启动 API
│   ├── dev-web.sh          # Shell: 启动 Web
│   └── dev-full.sh         # Shell: 完整模式
├── .vscode/
│   └── tasks.json          # VS Code 任务配置
├── QUICK_START.md          # 快速开始指南
├── README.md               # 主文档（已更新）
└── package.json            # npm 脚本（已更新）
```

### 🎨 用户体验改进

#### 日志输出示例

**完整模式** (`pnpm dev`):
```
🚀 Crab Wholesale - Development Server
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

[API] 🚀 Starting API server...
[API] ✅ Loading environment from .env
[API] 🔧 RUST_LOG: info,api_server=debug,sqlx=warn
[API] ⏳ Waiting for API server to be ready...
[API] ✅ API server is ready!

[WEB] 🚀 Starting Vite development server...
[WEB] ✅ Loading environment from .env.local
[WEB] 🔧 VITE_API_URL: http://localhost:3000/api

━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
✅ Development server(s) started!

📝 Press Ctrl+C to stop all servers
```

#### VS Code 任务界面

用户可以通过命令面板快速启动任务，无需记忆命令。

### 🐛 已解决的问题

1. **Tauri 启动慢** - 提供 Vite 单独启动选项，HMR 更快
2. **端口冲突** - 脚本自动检测端口占用，提供解决建议
3. **依赖未启动** - 脚本检测数据库/API 状态，询问是否启动
4. **多平台兼容** - Node.js 脚本支持 Windows，Shell 脚本支持 Unix
5. **日志混乱** - 彩色前缀区分不同服务的日志

### 💡 最佳实践建议

1. **日常前端开发**: `pnpm dev:web`
   - 最快的 HMR
   - 浏览器 DevTools
   - 独立的前端进程

2. **后端 API 调试**: `pnpm dev:api`
   - 清晰的后端日志
   - 快速重启
   - 使用 Postman/curl 测试

3. **全栈开发**: `pnpm dev`
   - 一次启动所有服务
   - 统一的日志输出
   - 适合新功能开发

4. **桌面功能测试**: `pnpm dev:tauri`
   - 完整的桌面体验
   - 测试原生 API
   - 准备发布前测试

### 🔜 未来改进

- [ ] 添加日志文件输出选项
- [ ] 支持远程 API 服务器配置
- [ ] 添加性能分析工具集成
- [ ] 支持自定义端口范围
- [ ] 添加 Docker 模式支持

### 📖 相关文档

- [脚本使用说明](./scripts/README.md)
- [快速开始指南](./QUICK_START.md)
- [主 README](./README.md)
- [基础设施文档](./INFRASTRUCTURE.md)

---

**总结**: 这套开发脚本系统提供了灵活的开发模式选择，极大提升了开发体验，特别是前端 UI 开发的速度。推荐日常开发使用 `pnpm dev:web` 模式。
