# 🎉 感谢使用这个模板！

你已经成功创建了一个基于 Tauri + Svelte 5 + Rust Axum 的项目。

## 🚀 快速开始

### 1. 克隆到本地

```bash
git clone <your-new-repo-url>
cd <your-project-name>
```

### 2. 安装依赖

```bash
pnpm install
```

### 3. 配置环境变量

```bash
# 复制后端配置
cp api-server/.env.example api-server/.env

# 编辑 .env 文件，至少需要设置：
# - DATABASE_URL (数据库连接)
# - JWT_SECRET (至少 32 字符)
```

### 4. 启动数据库

```bash
docker-compose up -d
```

### 5. 运行数据库迁移

```bash
cd api-server
DATABASE_URL=postgresql://crab_user:crab_password@localhost:5432/crab_wholesale sqlx migrate run
cd ..
```

### 6. 启动开发服务器

```bash
# 推荐：Web 开发模式（最快）
pnpm dev

# 或者：Tauri 桌面模式
pnpm dev:tauri
```

## 📚 重要文档

- **[快速开始指南](../QUICK_START.md)** - 详细的设置步骤
- **[开发指南](../DEVELOPMENT_GUIDE.md)** - 如何添加新功能
- **[基础设施文档](../INFRASTRUCTURE.md)** - 日志、错误处理等
- **[脚本说明](../scripts/README.md)** - 开发模式详解

## ✏️ 定制项目

### 快速定制（推荐）

使用项目初始化向导：

```bash
node scripts/create-project.js
```

会引导你配置：
- 项目名称
- 数据库配置
- 作者信息
- 等等...

### 手动定制

全局替换以下内容：

1. **项目名称**：
   - `crab-wholsale` → 你的项目名（kebab-case）
   - `crab_wholsale` → 你的项目名（snake_case）
   - `Crab Wholesale` → 你的项目显示名

2. **数据库配置**：
   - `crab_user` → 你的数据库用户
   - `crab_password` → 你的数据库密码
   - `crab_wholesale` → 你的数据库名

需要修改的文件：
```
package.json
Cargo.toml (所有 3 个)
docker-compose.yml
api-server/.env.example
src-tauri/tauri.conf.json
README.md
```

详见 [模板使用指南](../TEMPLATE_USAGE.md)

## 🛠️ 开发模式

| 命令 | 用途 |
|------|------|
| `pnpm dev` | 完整开发（API + Web）|
| `pnpm dev:web` | 仅前端（最快）|
| `pnpm dev:api` | 仅后端 |
| `pnpm dev:tauri` | 桌面应用 |

## 🎯 下一步

1. ✅ 阅读 [QUICK_START.md](../QUICK_START.md)
2. ✅ 配置环境变量
3. ✅ 运行开发服务器
4. ✅ 开始构建你的应用！

## 💡 提示

- 按 `Ctrl+Shift+D` 打开开发工具面板（仅开发模式）
- 使用 VS Code？按 `Ctrl+Shift+P` → `Tasks: Run Task` 快速启动
- 遇到问题？查看文档或提交 Issue

---

**祝你开发愉快！** 🚀
