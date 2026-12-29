# 螃蟹零售 · Crab Retail

面向门店的 Tauri 桌面收银系统。支持条码枪、散件与整箱混卖、会员定价、挂单取单、现金找零、银行卡记账、热敏小票、整单退货和营业日报。商品、客户组、供应商、采购入库、库存成本、阶梯价和报价共用同一套数据。

[收银台](docs/screenshots/pos.png) · [深色模式](docs/screenshots/pos-dark.png) · [收款](docs/screenshots/payment.png) · [营业日报](docs/screenshots/sales.png) · [热敏打印机接入](docs/PRINTING.md) · [小票样张](docs/screenshots/receipt.png)

**首次运行请创建新的 PostgreSQL 19 空库。** 本版重建了未发布的数据库基线。保留原开发库，给本版指定新的数据库或数据卷。通过启动进程提供连接配置，应用不会安装 PostgreSQL。

## 在这台 Mac 上体验

```sh
pnpm install --frozen-lockfile
pnpm demo:mac
```

登录 `admin`，密码 `admin123`。按 F2 输入 `6900000000012` 再回车，重复一次，再扫 `6900000000003`。按 F9 输入 200，预期应收 159 欧元，找零 41 欧元。可在「销售记录」整单退货。打印默认关闭，打开[打印设置](docs/PRINTING.md)后测试页会实际发送到所选设备。

演示命令构建并启动专用的未签名 Tauri 调试应用。每次新建临时数据库，只用本机私有 Unix 套接字，正常退出后清理数据库。请通过命令启动，勿在演示中使用真实交易或顾客资料。演示终端的小票机设置与正式终端分开保存。

需要下方的构建工具、`psql` 和 `cargo sqlx`。缺少工具时可安装 `brew install libpq`、`cargo install sqlx-cli --locked --no-default-features --features postgres,rustls`。脚本优先使用已安装的 PostgreSQL 19。Apple 芯片 Mac 缺少服务端时，使用 npm 将固定版本的 `@embedded-postgres/darwin-arm64` 下载到 `node_modules/.cache`。Intel Mac 请先安装 PostgreSQL 19。

## 本地启动

项目固定了 Node 26.15.1、pnpm 12.31.0 和 Rust 1.101.0。Node 版本见 `.node-version`。项目通过 `package.json` 固定 Volta 与 pnpm 脚本的 Node 运行时及 pnpm 版本，首次安装会下载所需运行时。rustup 读取 `rust-toolchain.toml`。数据库用 PostgreSQL 19。桌面模式还需要安装 [Tauri 平台依赖](https://v2.tauri.app/start/prerequisites/)。

在仓库根目录准备依赖和数据库。下面的 Compose 服务使用独立的 `retail_pg19` 卷，在本机的 5432 端口提供开发库。若端口已用，请修改端口映射并同步调整连接地址。

```sh
pnpm install --frozen-lockfile
# 仅首次初始化新数据卷时生成。保存在本机受保护的配置中，后续沿用同一密码。
export POSTGRES_PASSWORD="$(openssl rand -hex 24)"
docker compose up -d --wait
```

首次启动前，按 [.env.example](.env.example) 设置根目录的 `.env` 或导出环境变量。已有的环境变量优先。请妥善保存生成的密钥，所有共享同一会话的 API 实例使用同一密钥。

```sh
export DATABASE_URL="postgresql://crab_user:${POSTGRES_PASSWORD}@127.0.0.1:5432/crab_retail"
export JWT_SECRET="$(openssl rand -hex 32)"
export JWT_EXPIRATION=86400
export BOOTSTRAP_ADMIN_PASSWORD="$(openssl rand -hex 16)"
printf '首次登录密码 %s\n' "$BOOTSTRAP_ADMIN_PASSWORD"
pnpm dev
```

服务启动时自动执行迁移。只有用户表为空且提供了 `BOOTSTRAP_ADMIN_PASSWORD` 时，服务才会创建 `admin`。记录密码并在初始化后移除该变量。新增及重置密码要求 12 至 72 字节。会话有效期以秒计，范围为 1 至 31536000。

用初始化账号登录桌面应用。先创建分类、供应商、商品和包装条码，再登记入库。按 F2 扫码或搜索，按 F9 收款。挂单不占库存，取单按现价复核。收银成功会自动出库，退货自动回库，均无需手动登记库存流水。

收款单位为欧元。银行卡收款和退款需要在外部终端办理，应用仅记录结果。当前小票为购物与退货凭证，未接入税务开票系统。支持整单退货，暂不支持部分退货或混合支付。

## 运行方式

| 命令 | 用途 |
| --- | --- |
| `pnpm dev` 或 `pnpm dev:tauri` | 启动 Tauri、开发界面和内嵌服务 |
| `pnpm tauri build` | 构建本机平台的桌面包，签名和分发凭据另配 |
| `pnpm tauri build --debug --no-bundle` | 编译本机调试应用 |
| `pnpm build` | 为桌面端生成静态资源，生产构建仅在 Tauri 中连接服务 |
| `pnpm dev:preview` | 开发和测试专用，启动独立 API 与 Vite |
| `pnpm dev:api` 或 `pnpm dev:web` | 分别调试服务与界面 |

内嵌服务固定监听本机回环地址。Tauri 通过 `get_api_url` 告知界面实际端口。打印命令仅由桌面端提供。可在 **系统设置 → 热敏小票机** 选择网口或系统打印队列。[接入指南](docs/PRINTING.md) 包含点宽选择、测试和异常处理。

## 验证

```sh
pnpm peers check
pnpm format:check
pnpm lint
pnpm check
pnpm test
cargo fmt --all --check
SQLX_OFFLINE=true cargo clippy --locked --workspace --all-targets -- -D warnings
SQLX_OFFLINE=true cargo test --locked --workspace
```

Rust 集成测试需要 `DATABASE_URL` 指向**独立测试集群**，测试用户需要建库权限。SQLx 会给每条工作流建临时库。`SQLX_OFFLINE=true` 只控制编译期查询检查。[Cargo 配置](.cargo/config.toml) 默认启用离线编译，随仓库提供的 `.sqlx/` 支持初次空库启动。更改 SQL 或表结构后，用已完成迁移的开发库执行 `cargo sqlx prepare --workspace`，再执行 `cargo sqlx prepare --workspace --check`。

### 浏览器回归

在独立演示库上，去掉引导密码变量，运行 `pnpm dev:api` 让服务先完成迁移。另开终端，设置相同的 `DATABASE_URL`，导入一次 [演示数据](api-server/demo.sql)。演示账号为 `admin`，密码为 `admin123`，仅供本机临时测试。

```sh
psql "$DATABASE_URL" -v ON_ERROR_STOP=1 -1 -f api-server/demo.sql
VITE_API_URL=http://127.0.0.1:3000/api pnpm exec vite build --mode test
pnpm exec vite preview --host 127.0.0.1 --port 4173 --strictPort
```

使用本机 Chrome，另开终端运行以下回归。第一套覆盖登录、查价、窄屏详情与报价。第二套会真实写入销售和退货记录，模拟提交后丢失响应并按原单重试，务必使用临时演示库。

```sh
pnpm test:browser
RETAIL_TEST_URL=http://127.0.0.1:4173 pnpm test:retail
```

## 设计与开发

- [升级说明](docs/UPGRADE.md) 记录业务约定、设计决策、对比度检查与验证边界。
- [部署指南](docs/DEPLOYMENT.md) 说明桌面配置和多台收银机接入方式。
- [API 说明](api-server/README.md) 记录认证、资源、分页、定价、库存、销售及退货协议。
- [CI](.github/workflows/ci.yml) 在临时 PostgreSQL 上运行前端检查、API 集成测试和浏览器回归，并为 macOS、Windows 配置桌面编译和打印单测。
- 按 `⌘⇧D` 或 `Ctrl+Shift+D` 打开开发环境的诊断面板。

项目代码使用 MIT 许可。随应用分发的两份 Noto 字体使用 [SIL OFL 1.1](src-tauri/fonts/OFL.txt)。
