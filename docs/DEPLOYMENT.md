# 部署指南 / Deployment Guide

本应用支持两种部署模式：Tauri 桌面应用和纯 Web 客户端。

## 模式 1: Tauri 桌面应用（完整功能）

### 开发模式
```bash
# 启动完整应用（前端 + 嵌入式 API server）
pnpm tauri dev
```

### 生产构建
```bash
# 构建桌面应用
pnpm tauri build

# 输出位置
# macOS: src-tauri/target/release/bundle/dmg/
# Windows: src-tauri/target/release/bundle/msi/
# Linux: src-tauri/target/release/bundle/appimage/
```

### 特性
- ✅ 嵌入式 API server（自动启动）
- ✅ 自动端口冲突处理（3000-3010）
- ✅ 原生功能支持（文件系统、通知等）
- ✅ 离线可用（本地数据库）
- ✅ 无需配置 API URL

---

## 模式 2: 纯 Web 客户端（浏览器）

### 前提条件
- 独立部署的 API server
- 配置 CORS 允许 Web 客户端域名

### 1. 部署 API Server

```bash
cd api-server

# 构建生产版本
cargo build --release

# 配置环境变量
export DATABASE_URL=postgresql://user:password@host:5432/dbname
export JWT_SECRET=your-production-secret-key
export SERVER_PORT=3000
export CORS_MODE=strict
export CORS_ALLOWED_ORIGINS=https://app.yourdomain.com

# 运行
./target/release/api-server
```

### 2. 构建前端

```bash
# 创建 .env.local 配置
echo "VITE_API_URL=https://api.yourdomain.com/api" > .env.local

# 构建静态文件
pnpm build

# 输出目录: dist/
```

### 3. 部署前端

将 `dist/` 目录部署到任意静态托管服务：

- **Vercel**: `vercel --prod`
- **Netlify**: `netlify deploy --prod --dir=dist`
- **Nginx**:
  ```nginx
  server {
      listen 80;
      server_name app.yourdomain.com;

      root /path/to/dist;
      index index.html;

      location / {
          try_files $uri $uri/ /index.html;
      }
  }
  ```

### 特性对比

| 功能 | Tauri 桌面应用 | 纯 Web 客户端 |
|------|--------------|-------------|
| 安装方式 | 下载 installer | 浏览器访问 |
| API 连接 | 本地嵌入 | 远程服务器 |
| 离线使用 | ✅ 支持 | ❌ 需要网络 |
| 文件系统访问 | ✅ 支持 | ❌ 受限 |
| 原生通知 | ✅ 支持 | ⚠️ 浏览器限制 |
| 自动更新 | ✅ Tauri 支持 | ✅ 刷新即更新 |
| 跨平台 | Windows/Mac/Linux | 任意浏览器 |

---

## 环境变量配置

### API Server (.env)
```bash
# 数据库
DATABASE_URL=postgresql://user:password@localhost:5432/dbname

# 服务器
SERVER_HOST=127.0.0.1
SERVER_PORT=3000

# CORS（开发/生产）
CORS_MODE=permissive  # 或 strict
# CORS_ALLOWED_ORIGINS=https://app1.com,https://app2.com

# JWT
JWT_SECRET=your-secret-key
JWT_EXPIRATION=86400

# 日志
RUST_LOG=info,api_server=debug
```

### 前端 (.env.local)
```bash
# 仅浏览器模式需要
# Tauri 模式会自动通过 get_api_url 命令获取
VITE_API_URL=https://api.yourdomain.com/api
```

---

## 常见问题

### Q: 端口 3000 被占用怎么办？
A: API server 会自动尝试 3001-3010。查看日志获取实际端口。

### Q: CORS 错误？
A: 开发模式使用 `CORS_MODE=permissive`，生产模式设置具体的 `CORS_ALLOWED_ORIGINS`。

### Q: 如何切换 API 地址？
A:
- Tauri：自动检测，无需配置
- 浏览器：设置 `VITE_API_URL` 环境变量

### Q: 前端如何判断运行环境？
A: 自动检测 `window.__TAURI_INTERNALS__`，无需手动配置。

---

## 生产部署检查清单

### API Server
- [ ] 使用强密码的生产数据库
- [ ] 设置强 JWT_SECRET
- [ ] 配置 CORS_ALLOWED_ORIGINS（不要用 permissive）
- [ ] 启用 HTTPS（使用 reverse proxy）
- [ ] 配置防火墙规则
- [ ] 设置日志轮转
- [ ] 配置数据库备份

### 前端
- [ ] 设置正确的 VITE_API_URL
- [ ] 启用 HTTPS
- [ ] 配置 CDN（可选）
- [ ] 设置 CSP headers
- [ ] 测试所有功能在纯浏览器环境下工作

### 监控
- [ ] API server 健康检查: `GET /api/health`
- [ ] 数据库连接监控
- [ ] 错误日志收集
- [ ] 性能监控（可选）
