# 局域网多终端部署指南

## 架构说明

当前架构完全支持局域网多终端访问，有以下几种部署方案：

---

## 方案 1: 中心化 API Server + 多终端客户端

### 架构图
```
局域网
├── 服务器 (192.168.1.100)
│   └── API Server (端口 3000)
│       └── PostgreSQL
│
├── 终端 1 (Windows PC)
│   └── Web 浏览器访问
│
├── 终端 2 (Mac)
│   └── Web 浏览器访问
│
├── 终端 3 (平板)
│   └── Web 浏览器访问
│
└── 终端 4 (任意设备)
    └── Tauri 桌面应用（配置连接中心 API）
```

### 配置步骤

#### 1. 在服务器上部署 API Server

```bash
cd api-server

# 编辑 .env 配置
cat > .env << 'EOF'
# 数据库配置
DATABASE_URL=postgresql://crab_user:crab_password@localhost:5432/crab_wholesale

# 重要：绑定到 0.0.0.0 允许局域网访问
SERVER_HOST=0.0.0.0
SERVER_PORT=3000

# CORS 配置：允许局域网所有来源
CORS_MODE=permissive

# JWT 配置
JWT_SECRET=your-production-secret
JWT_EXPIRATION=86400

# 日志
RUST_LOG=info,api_server=debug
EOF

# 启动 API Server
cargo run --release
```

**重要**：`SERVER_HOST=0.0.0.0` 允许外部访问，如果只用 `127.0.0.1` 则只能本机访问。

#### 2. 测试 API 可访问性

从其他设备测试：
```bash
# 替换为服务器实际IP
curl http://192.168.1.100:3000/api/health

# 应该返回：{"status":"ok","version":"0.1.0"}
```

#### 3. 客户端配置（Web 浏览器）

各终端通过浏览器访问：

**方式 A：构建时配置**
```bash
# 在前端项目中创建 .env.local
echo "VITE_API_URL=http://192.168.1.100:3000/api" > .env.local

# 构建
pnpm build

# 部署 dist/ 到任意 Web 服务器
# 或者直接用 Nginx 反向代理
```

**方式 B：开发模式**
```bash
# 各终端直接访问开发服务器
VITE_API_URL=http://192.168.1.100:3000/api pnpm dev

# 然后访问 http://localhost:1420
```

#### 4. 客户端配置（Tauri 桌面应用）

修改 Tauri 配置以连接到中心 API Server：

编辑 `src-tauri/src/lib.rs`：
```rust
// 在 setup 函数中添加环境变量检测
let use_remote_api = std::env::var("USE_REMOTE_API")
    .unwrap_or_else(|_| "false".to_string()) == "true";

if use_remote_api {
    // 使用远程 API，不启动嵌入式 server
    tracing::info!("Using remote API server");
} else {
    // 启动嵌入式 API server（默认行为）
    tauri::async_runtime::spawn(async move {
        // ... 现有的嵌入式 API 启动代码
    });
}
```

启动时配置：
```bash
# 使用远程 API
USE_REMOTE_API=true VITE_API_URL=http://192.168.1.100:3000/api pnpm tauri dev
```

---

## 方案 2: 每个终端独立 API Server

### 架构图
```
局域网
├── 终端 1 (Windows PC)
│   └── Tauri 应用 + 嵌入式 API
│       └── 本地 PostgreSQL
│
├── 终端 2 (Mac)
│   └── Tauri 应用 + 嵌入式 API
│       └── 本地 PostgreSQL
│
└── 数据同步（可选）
    └── 通过 API 定期同步数据
```

### 特点
- ✅ 每个终端完全独立运行
- ✅ 离线可用
- ⚠️ 数据分散，需要同步机制

---

## 方案 3: 混合模式

### 架构图
```
局域网
├── 中心服务器 (192.168.1.100)
│   └── API Server + PostgreSQL
│
├── 办公室终端
│   └── Web 浏览器 → 中心 API
│
└── 移动办公终端
    └── Tauri 应用 + 嵌入式 API
        ├── 在线：连接中心 API
        └── 离线：使用本地 API
```

---

## 网络配置清单

### 服务器端

- [ ] API Server 绑定到 `0.0.0.0:3000`
- [ ] 防火墙允许端口 3000
- [ ] PostgreSQL 配置（本地或远程）
- [ ] CORS 设置为 permissive 或配置具体来源
- [ ] 可选：配置 Nginx 反向代理（HTTPS）

### 客户端（Web）

- [ ] 配置 `VITE_API_URL=http://服务器IP:3000/api`
- [ ] 确保网络可达（ping 测试）
- [ ] 浏览器访问测试

### 客户端（Tauri）

**选项 A：使用嵌入式 API**
- [ ] 默认配置，无需修改
- [ ] 每个终端独立数据库

**选项 B：连接中心 API**
- [ ] 设置 `USE_REMOTE_API=true`
- [ ] 设置 `VITE_API_URL=http://服务器IP:3000/api`
- [ ] 禁用嵌入式 API 启动

---

## 安全建议

### 局域网内部使用
```bash
# 服务器配置
SERVER_HOST=0.0.0.0
CORS_MODE=permissive  # 局域网内可以宽容
JWT_SECRET=strong-random-secret
```

### 公网暴露（不推荐，如需要：）
```bash
# 服务器配置
SERVER_HOST=0.0.0.0
CORS_MODE=strict
CORS_ALLOWED_ORIGINS=https://yourdomain.com
JWT_SECRET=very-strong-random-secret

# 必须配置 HTTPS（使用 Nginx + Let's Encrypt）
```

---

## 测试场景

### 场景 1: 单服务器多浏览器
1. 服务器启动 API (0.0.0.0:3000)
2. 终端 A 浏览器访问 `http://192.168.1.100:3000`
3. 终端 B 浏览器访问 `http://192.168.1.100:3000`
4. 两个终端可以同时登录（不同账号）

### 场景 2: Tauri 混合模式
1. 服务器启动 API
2. 终端 A 运行 Tauri（嵌入式 API）- 离线工作
3. 终端 B 运行 Tauri（连接中心 API）- 在线协作
4. 终端 C Web 浏览器访问中心 API

---

## 常见问题

### Q: 如何让局域网其他设备访问？
A: API Server 必须绑定 `0.0.0.0`，而不是 `127.0.0.1`。

### Q: CORS 错误？
A: 开发环境设置 `CORS_MODE=permissive`，允许所有来源。

### Q: 如何知道服务器 IP？
A:
```bash
# Linux/Mac
ip addr show | grep inet

# Windows
ipconfig
```

### Q: 多终端登录冲突吗？
A: 不冲突。JWT token 独立，支持多设备同时登录。

### Q: 数据库能支持多终端并发吗？
A: PostgreSQL 完全支持并发访问，使用事务保证数据一致性。

### Q: 如何配置离线+在线混合模式？
A: 前端可以检测 API 可用性，自动切换本地/远程 API。（需要额外开发）

---

## 性能优化

### 局域网优化
- 使用千兆网络（1Gbps）
- API Server 使用 SSD 数据库存储
- 配置数据库连接池（SQLx 默认已优化）

### 响应时间参考
- 局域网 API 调用：< 10ms
- 数据库查询：< 50ms
- 登录验证：< 100ms

---

## 示例：Nginx 反向代理配置

如果希望通过域名访问（局域网内部 DNS）：

```nginx
# /etc/nginx/sites-available/crab-wholesale

server {
    listen 80;
    server_name warehouse.local;  # 配置内部 DNS

    # API 代理
    location /api {
        proxy_pass http://127.0.0.1:3000;
        proxy_http_version 1.1;
        proxy_set_header Upgrade $http_upgrade;
        proxy_set_header Connection 'upgrade';
        proxy_set_header Host $host;
        proxy_cache_bypass $http_upgrade;
        proxy_set_header X-Real-IP $remote_addr;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
    }

    # 前端静态文件
    location / {
        root /var/www/crab-wholesale/dist;
        try_files $uri $uri/ /index.html;
    }
}
```

启用配置：
```bash
sudo ln -s /etc/nginx/sites-available/crab-wholesale /etc/nginx/sites-enabled/
sudo nginx -t
sudo systemctl reload nginx
```

客户端访问：`http://warehouse.local`
