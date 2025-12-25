#!/bin/bash
# 同时启动后端 API 和前端 Vite 开发服务器

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

echo "🚀 Starting full development environment..."
echo "   - API server (Rust/Axum)"
echo "   - Vite dev server (Svelte)"
echo ""
echo "💡 Use this mode for fast frontend development"
echo "💡 Use 'pnpm tauri dev' for full desktop app development"
echo ""

# 检查是否安装了 concurrently
if ! command -v concurrently &> /dev/null; then
    echo "⚠️  'concurrently' is not installed"
    echo "📦 Installing concurrently..."
    npm install -g concurrently
fi

# 使用 concurrently 同时运行两个服务
concurrently \
    --names "API,WEB" \
    --prefix-colors "cyan,magenta" \
    --kill-others \
    "bash $SCRIPT_DIR/dev-api.sh" \
    "bash $SCRIPT_DIR/dev-web.sh"
