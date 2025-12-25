# 🚀 快速开始指南

## 第一次运行项目

### 1. 克隆项目并安装依赖

```bash
git clone <repository-url>
cd crab-wholsale
pnpm install
```

### 2. 启动数据库

```bash
# 启动 PostgreSQL（使用 Docker）
docker-compose up -d

# 等待数据库启动（3-5 秒）
sleep 5
```

### 3. 配置环境变量

```bash
# 后端配置
cp api-server/.env.example api-server/.env

# 前端配置（可选，仅浏览器模式需要）
cp .env.local.example .env.local

# 编辑 .env 文件，确保 JWT_SECRET 至少 32 字符
vim api-server/.env
```

### 4. 选择开发模式并启动

#### 方式 A: 快速 Web 开发（推荐新手）

最简单的方式，一条命令启动全部：

```bash
pnpm dev
```

浏览器访问: http://localhost:1420

#### 方式 B: 分离模式（推荐日常开发）

**终端 1 - 启动后端**:
```bash
pnpm dev:api
```

**终端 2 - 启动前端**:
```bash
pnpm dev:web
```

浏览器访问: http://localhost:1420

#### 方式 C: Tauri 桌面应用

```bash
pnpm dev:tauri
```

会打开桌面应用窗口。

### 5. 登录系统

默认管理员账号：
- **用户名**: `admin`
- **密码**: `admin123`
- **权限**: 超级管理员（所有权限）

## 🎯 开发工作流程

### 前端 UI 开发（最常用）

```bash
# 启动后端（保持运行）
pnpm dev:api

# 在另一个终端启动前端
pnpm dev:web
```

**优势**:
- ⚡ Vite HMR 极速热重载
- 🔍 浏览器 DevTools 方便调试
- 🛠️ 按 `Ctrl+Shift+D` 打开开发工具面板

### 后端 API 开发

```bash
# 仅启动后端
pnpm dev:api

# 使用 curl 测试 API
curl -X POST http://localhost:3000/api/auth/login \
  -H "Content-Type: application/json" \
  -d '{"username":"admin","password":"admin123"}'
```

### 桌面应用开发

```bash
# 启动完整 Tauri 应用
pnpm dev:tauri
```

## 🔧 常用命令

### 开发相关

```bash
pnpm dev           # 完整开发模式（API + Web）
pnpm dev:web       # 仅前端 Vite 服务器
pnpm dev:api       # 仅后端 API 服务器
pnpm dev:tauri     # Tauri 桌面应用
```

### 代码质量

```bash
pnpm check         # TypeScript 类型检查
pnpm lint          # ESLint 代码检查
pnpm format        # 格式化代码
pnpm format:check  # 检查代码格式
```

### 构建

```bash
pnpm build         # 构建前端
pnpm tauri build   # 构建桌面应用
```

### 数据库

```bash
docker-compose up -d     # 启动 PostgreSQL
docker-compose down      # 停止 PostgreSQL
docker-compose logs -f   # 查看数据库日志
```

## 🐛 常见问题

### Q: 启动失败，提示数据库连接错误？

**A**: 确保 PostgreSQL 正在运行：

```bash
# 检查数据库状态
docker-compose ps

# 如果未运行，启动数据库
docker-compose up -d

# 查看数据库日志
docker-compose logs postgres
```

### Q: 端口被占用？

**A**: 查找并关闭占用端口的进程：

```bash
# 查找占用 3000 端口的进程（后端）
lsof -i :3000

# 查找占用 1420 端口的进程（前端）
lsof -i :1420

# 关闭进程
kill -9 <PID>
```

或者修改端口：

```bash
# 修改后端端口
export SERVER_PORT=3001
pnpm dev:api

# 前端会自动适配
```

### Q: 前端启动但无法连接 API？

**A**: 确保后端正在运行：

```bash
# 检查 API 健康状态
curl http://localhost:3000/api/health

# 如果失败，启动后端
pnpm dev:api
```

### Q: JWT_SECRET 验证错误？

**A**: 确保 JWT_SECRET 至少 32 字符：

```bash
# 编辑 .env 文件
vim api-server/.env

# 设置足够长的密钥
JWT_SECRET=your-super-secret-jwt-key-change-this-in-production-min-32-chars
```

### Q: 如何查看详细日志？

**A**: 启用调试日志：

```bash
# 启用后端详细日志
RUST_LOG=debug pnpm dev:api

# 启用前端详细日志（在浏览器控制台）
__logger.setLevel('DEBUG')

# 或按 Ctrl+Shift+D 打开 DevTools 查看日志
```

### Q: TypeScript 报错？

**A**: 运行类型检查：

```bash
pnpm check
```

如果有错误，按提示修复。

## 📱 访问应用

### 开发环境

- **Web 模式**: http://localhost:1420
- **API 文档**: http://localhost:3000/api/health
- **DevTools**: 按 `Ctrl+Shift+D`（仅开发模式）

### 浏览器推荐

推荐使用 Chrome 或 Edge 进行开发，DevTools 功能更强大。

## 🎨 开发工具

### VS Code 集成

按 `Ctrl+Shift+P` 打开命令面板，输入 `Tasks: Run Task`，可以看到预配置的任务：

- 🚀 Dev: Full Stack (API + Web)
- 🌐 Dev: Web Only (Vite)
- 🔧 Dev: API Only (Rust)
- 🖥️ Dev: Tauri Desktop
- 🐳 Start PostgreSQL
- 🛑 Stop PostgreSQL

### 前端 DevTools

开发模式下，按 `Ctrl+Shift+D` 或点击右下角 🛠️ 图标打开：

- **日志** - 查看、导出前端日志
- **认证** - 查看登录状态、权限、Token
- **性能** - 查看内存使用、环境变量

### 浏览器控制台

```javascript
// 可用的调试工具
__logger          // 日志系统
__errorBoundary   // 错误边界

// 示例
__logger.setLevel('DEBUG')
__logger.getRecentLogs(100)
```

## 📚 下一步

- 📖 阅读 [开发指南](./DEVELOPMENT_GUIDE.md) 了解如何添加新功能
- 🏗️ 阅读 [基础设施文档](./INFRASTRUCTURE.md) 了解日志、错误处理等
- 📜 阅读 [脚本说明](./scripts/README.md) 了解各种开发模式的详细说明
- 🔧 查看 [API 文档](./api-server/README.md) 了解后端架构

## 💡 最佳实践

1. **日常开发**: 使用 `pnpm dev:web`，HMR 速度最快
2. **API 测试**: 使用 `pnpm dev:api` + Postman/curl
3. **桌面测试**: 使用 `pnpm dev:tauri` 测试原生功能
4. **提交前**: 运行 `pnpm check` 和 `pnpm lint` 确保代码质量
5. **格式化**: 使用 `pnpm format` 统一代码风格

## 🎯 技术栈快速参考

- **前端**: Svelte 5 + Vite + Tailwind CSS
- **后端**: Rust + Axum + PostgreSQL
- **桌面**: Tauri v2
- **状态管理**: Svelte Runes (`$state`, `$derived`)
- **路由**: Routify v3
- **认证**: JWT + bcrypt

---

**遇到问题？** 查看 [故障排查](#-常见问题) 或提交 Issue。
