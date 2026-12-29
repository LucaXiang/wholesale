# Tauri 桌面部署

[首次配置](../README.md#本地启动) · [多终端接入](NETWORK_DEPLOYMENT.md) · [热敏小票机](PRINTING.md)

1. 在目标平台安装 [Tauri 依赖](https://v2.tauri.app/start/prerequisites/)。从仓库根目录执行 `pnpm install --frozen-lockfile` 和 `pnpm tauri build`。本机调试构建可用 `pnpm tauri build --debug --no-bundle`。正式分发前配置签名和公证。
2. 另行提供新的 PostgreSQL 19 数据库。账号需要应用迁移和读写业务数据的权限。开发用 Compose 使用独立卷 `retail_pg19`，需通过环境变量提供独立的数据库密码。保留旧库，勿将演示 SQL 导入业务库。
3. 给桌面进程提供 `DATABASE_URL` 和至少 32 字节的随机 `JWT_SECRET`。首次初始化空库时给出 `BOOTSTRAP_ADMIN_PASSWORD`，创建管理员后移除。默认会话 86400 秒。调试构建可从工作目录向上读取 `.env`，发布构建从启动进程获取配置。图形启动器不一定继承终端变量，需要在启动环境中配置。切勿将数据库密码和密钥写入前端构建参数。
4. 启动应用，核对登录、商品和库存，再完成一笔受控收款、打印与退货验证。用独立账号分配收银、退货与打印配置权限。

内嵌服务仅监听 `127.0.0.1`。`SERVER_PORT` 默认 3000，冲突时应用尝试后续端口，通过 IPC 发现实际地址。正式桌面包使用自带资源。独立 API、Vite 和测试模式只用于开发验证。
