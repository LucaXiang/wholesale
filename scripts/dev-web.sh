#!/bin/bash
# 快速启动前端 Vite 开发服务器（不使用 Tauri）

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"

echo "🚀 Starting Vite development server..."
echo "📂 Project root: $PROJECT_ROOT"
echo ""

# 加载环境变量
if [ -f "$PROJECT_ROOT/.env.local" ]; then
    echo "✅ Loading environment from .env.local"
else
    echo "⚠️  No .env.local file found"
    echo "💡 API URL will auto-detect or use default: http://localhost:3000/api"
fi

echo ""
echo "🔧 Configuration:"
echo "   VITE_API_URL: ${VITE_API_URL:-http://localhost:3000/api (default)}"
echo "   VITE_LOG_LEVEL: ${VITE_LOG_LEVEL:-INFO (default)}"
echo ""

# 检查 API 服务器是否运行
if ! curl -s http://localhost:3000/api/health > /dev/null 2>&1; then
    echo "⚠️  API server is not running on http://localhost:3000"
    echo "💡 Start it with: pnpm dev:api"
    echo ""
    echo "You can still start the frontend, but API calls will fail."
    echo ""
    read -p "Do you want to continue anyway? (y/N) " -n 1 -r
    echo
    if [[ ! $REPLY =~ ^[Yy]$ ]]; then
        echo "❌ Cancelled"
        exit 1
    fi
else
    echo "✅ API server is ready"
fi

echo ""
echo "🔨 Starting Vite development server..."
echo "   Press Ctrl+C to stop"
echo ""
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""

cd "$PROJECT_ROOT"
pnpm vite dev
