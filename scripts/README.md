# 开发入口

从仓库根目录执行 `pnpm dev` 启动 Tauri 桌面应用。桌面端使用 `pnpm dev:web` 启动 Vite，Rust 进程负责内嵌服务。数据库和初始化步骤见[项目说明](../README.md)。

`dev.js` 管理开发预览进程。`pnpm dev:preview`、`pnpm dev:api`、`pnpm dev:web` 分别提供本机联调、独立服务和前端调试，三个 shell 入口调用同一个脚本。服务端从根目录的 `.env` 读取配置，进程环境优先。浏览器调试模式可通过 `.env.local` 提供 `VITE_API_URL`。

`pnpm demo:mac` 调用 `demo-macos.sh`，构建 Tauri 演示包并运行临时门店，见[体验说明](../README.md#在这台-mac-上体验)。
