# 🎯 模板使用指南

> 本文保留早期架构和开发背景。当前命令、数据库结构与认证约定请以[项目说明](../README.md)、[升级说明](UPGRADE.md)及 [API 文档](../api-server/README.md)为准。

这是一个完整的 **Tauri + Svelte 5 + Rust Axum + PostgreSQL** 项目模板，提供了完整的基础设施和开发工具。

## 特性

- ✅ 完整的认证和权限系统（JWT + RBAC）
- ✅ 结构化日志系统（前后端）
- ✅ 错误处理和错误边界
- ✅ 开发工具面板（DevTools）
- ✅ 多种开发模式（Web/API/Tauri）
- ✅ 完整的开发文档

## 使用方法

### 方式 1: GitHub Template（最简单）

1. 在 GitHub 上点击 "Use this template" 按钮
2. 创建新仓库
3. 克隆到本地
4. 运行初始化脚本：
   ```bash
   pnpm install
   node scripts/create-project.js
   ```

### 方式 2: degit（快速）

```bash
# 克隆模板（无 git 历史）
npx degit your-username/crab-wholsale my-project

# 进入项目目录
cd my-project

# 安装依赖
pnpm install

# 运行初始化脚本
node scripts/create-project.js
```

### 方式 3: Git Clone（手动）

```bash
# 克隆仓库
git clone https://github.com/your-username/crab-wholsale.git my-project
cd my-project

# 删除 git 历史
rm -rf .git
git init

# 安装依赖
pnpm install

# 运行初始化脚本（自动替换项目名称等）
node scripts/create-project.js
```

## 初始化脚本

`scripts/create-project.js` 会引导你完成项目配置：

1. **项目名称** - 英文名，小写，使用 `-` 分隔
2. **显示名称** - 中文名或其他语言
3. **项目描述** - 简短描述
4. **作者信息** - 你的名字
5. **数据库配置** - 数据库名、用户名、密码

脚本会自动替换以下文件中的占位符：

- `package.json`
- `Cargo.toml` (所有)
- `tauri.conf.json`
- `docker-compose.yml`
- `.env.example` 文件
- `README.md`

## 手动配置（不使用脚本）

如果你不想使用初始化脚本，可以手动替换：

### 1. 项目名称

全局替换以下内容：

- `crab-wholsale` → 你的项目名（kebab-case）
- `crab_wholsale` → 你的项目名（snake_case）
- `Crab Wholesale` → 你的项目显示名

**需要修改的文件**:
```
package.json
Cargo.toml
src-tauri/Cargo.toml
src-tauri/tauri.conf.json
api-server/Cargo.toml
README.md
docker-compose.yml
```

### 2. 数据库配置

替换数据库相关：

- `crab_user` → 你的数据库用户
- 数据库密码仅通过本机环境提供，请勿写入项目模板
- `crab_wholesale` → 你的数据库名

**需要修改的文件**:
```
docker-compose.yml
api-server/.env.example
.env.example
```

### 3. 项目描述

更新 `package.json` 和 `README.md` 中的描述。

## 清理不需要的内容

### 保留框架，删除业务代码

如果你想要纯净的模板（无示例业务代码）：

```bash
# 删除示例页面（保留布局）
rm -rf src/routes/app/*

# 仅保留 dashboard
mkdir -p src/routes/app
cat > src/routes/app/dashboard.svelte << 'EOF'
<script lang="ts">
</script>

<div class="container p-6">
  <h1 class="text-2xl font-bold">欢迎</h1>
  <p class="mt-4 text-muted-foreground">开始构建你的应用吧！</p>
</div>
EOF

# 清理权限定义（仅保留 dashboard）
# 编辑 src/lib/navigation/app-nav.ts
```

### 保留所有示例

如果你想保留示例代码作为参考：

- 保持原样
- 参考 `DEVELOPMENT_GUIDE.md` 学习如何添加新功能
- 参考现有代码学习最佳实践

## 目录结构说明

```
your-project/
├── api-server/              # 后端 API（Rust/Axum）
│   ├── src/
│   │   ├── api/            # API 路由和中间件
│   │   ├── db/             # 数据库 Model 和 Repository
│   │   ├── services/       # 业务逻辑
│   │   ├── dto/            # 数据传输对象
│   │   ├── config.rs       # 配置管理
│   │   ├── logger.rs       # 日志系统
│   │   ├── lib.rs          # 库入口（Tauri 嵌入）
│   │   └── main.rs         # 独立运行入口
│   └── migrations/         # 数据库迁移
│
├── src/                     # 前端（Svelte 5）
│   ├── routes/             # 页面路由（Routify）
│   ├── lib/
│   │   ├── api/           # API 客户端
│   │   ├── auth/          # 认证状态管理
│   │   ├── components/    # UI 组件
│   │   ├── layout/        # 布局组件
│   │   ├── navigation/    # 导航配置
│   │   └── utils/         # 工具函数
│   └── App.svelte
│
├── src-tauri/              # Tauri 桌面应用
│   └── src/
│       └── lib.rs          # 嵌入 API Server
│
├── scripts/                # 开发脚本
│   ├── dev.js             # 开发服务器启动
│   ├── create-project.js  # 项目初始化向导
│   └── README.md          # 脚本说明
│
└── docs/                   # 文档
    ├── QUICK_START.md          # 快速开始
    ├── DEVELOPMENT_GUIDE.md    # 开发指南
    ├── INFRASTRUCTURE.md       # 基础设施文档
    └── TEMPLATE_USAGE.md       # 模板使用（本文件）
```

## 核心技术栈

### 前端
- **框架**: Svelte 5（Runes API）
- **路由**: Routify 3（文件路由）
- **样式**: Tailwind CSS 4 + shadcn-svelte
- **构建**: Vite 7

### 后端
- **框架**: Rust + Axum 0.8
- **数据库**: PostgreSQL 16 + SQLx 0.8
- **认证**: JWT + bcrypt
- **日志**: tracing + tracing-subscriber

### 桌面
- **框架**: Tauri v2
- **特性**: 嵌入式 API Server

## 开发模式

```bash
# 完整开发（推荐日常开发）
pnpm dev

# 仅前端（最快的 HMR）
pnpm dev:web

# 仅后端
pnpm dev:api

# Tauri 桌面应用
pnpm dev:tauri
```

详见 [scripts/README.md](./scripts/README.md)

## 基础设施特性

### 日志系统

- ✅ 前后端结构化日志
- ✅ 请求日志中间件（自动记录 HTTP 请求）
- ✅ 彩色日志输出
- ✅ 日志级别控制

### 错误处理

- ✅ 统一的错误类型系统
- ✅ 数据库错误自动映射
- ✅ 全局错误边界（前端）
- ✅ 用户友好的错误消息

### 配置管理

- ✅ 环境变量验证
- ✅ 敏感信息脱敏
- ✅ 开发/生产模式自动切换

### 开发工具

- ✅ DevTools 面板（`Ctrl+Shift+D`）
- ✅ VS Code 任务集成
- ✅ 浏览器控制台调试工具

详见 [INFRASTRUCTURE.md](./INFRASTRUCTURE.md)

## 添加新功能

参考 [DEVELOPMENT_GUIDE.md](./DEVELOPMENT_GUIDE.md)，完整示例教你如何：

1. 创建数据库迁移
2. 实现后端 API（Model → Repository → DTO → Routes）
3. 实现前端页面
4. 配置权限和路由

## 部署

### 后端 API

```bash
cd api-server
cargo build --release
./target/release/api-server
```

### 前端（纯 Web）

```bash
pnpm build
# 部署 dist/ 目录到 CDN/静态托管
```

### Tauri 桌面应用

```bash
pnpm tauri build
# 生成的安装包在 src-tauri/target/release/bundle/
```

## 常见定制

### 1. 修改主题颜色

编辑 `src/app.css`，修改 Tailwind CSS 变量。

### 2. 修改侧边栏

编辑 `src/lib/navigation/app-nav.ts`。

### 3. 添加新的数据库表

参考 `DEVELOPMENT_GUIDE.md` 的数据库迁移部分。

### 4. 自定义权限

编辑 `src/lib/navigation/app-nav.ts` 中的 `AppNavKey` 类型。

## 生产环境建议

### 安全

- ✅ 修改 `JWT_SECRET` 为强密码（至少 32 字符）
- ✅ 使用 HTTPS
- ✅ 限制 CORS 来源
- ✅ 定期更新依赖

### 性能

- ✅ 启用 JSON 日志（`LOG_JSON=true`）
- ✅ 调整数据库连接池大小
- ✅ 使用生产模式构建

### 监控

- ✅ 集成日志收集服务（Loki, ELK）
- ✅ 错误追踪（Sentry）
- ✅ 性能监控（New Relic）

## 社区和支持

- 📖 [完整文档](./README.md)
- 🐛 [提交 Issue](https://github.com/your-username/your-repo/issues)
- 💬 [讨论区](https://github.com/your-username/your-repo/discussions)

## License

MIT

---

**开始构建你的应用吧！** 🚀

如有问题，请参考文档或提交 Issue。
