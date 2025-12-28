#!/bin/bash
# 快速启动后端 API 服务器（开发模式）

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
API_DIR="$PROJECT_ROOT/api-server"

echo "🚀 Starting API server in development mode..."
echo "📂 Project root: $PROJECT_ROOT"
echo ""

# 加载环境变量
if [ -f "$API_DIR/.env" ]; then
    echo "✅ Loading environment from $API_DIR/.env"
    # Create a temporary file with comments removed to avoid export errors
    grep -v '^\s*#' "$API_DIR/.env" | grep -v '^\s*$' > "$API_DIR/.env.tmp"
    set -a
    source "$API_DIR/.env.tmp"
    set +a
    rm "$API_DIR/.env.tmp"
else
    echo "⚠️  No .env file found, using defaults"
fi

# 设置开发模式默认值
export RUST_LOG="${RUST_LOG:-info,api_server=debug,sqlx=warn,tower_http=debug}"
export LOG_JSON="${LOG_JSON:-false}"

echo "🔧 Configuration:"
echo "   RUST_LOG: $RUST_LOG"
echo "   LOG_JSON: $LOG_JSON"
echo "   SERVER_PORT: ${SERVER_PORT:-3000}"
echo ""

# 检查 PostgreSQL 是否运行
if ! pg_isready -h localhost -p 5432 > /dev/null 2>&1; then
    echo "⚠️  PostgreSQL is not running on localhost:5432"
    echo "💡 Start it with: docker-compose up -d"
    echo ""
    read -p "Do you want to start PostgreSQL now? (y/N) " -n 1 -r
    echo
    if [[ $REPLY =~ ^[Yy]$ ]]; then
        echo "🐳 Starting PostgreSQL with docker-compose..."
        cd "$PROJECT_ROOT"
        docker-compose up -d
        echo "⏳ Waiting for PostgreSQL to be ready..."
        sleep 3
    else
        echo "❌ Cannot start API server without database"
        exit 1
    fi
fi

echo "✅ PostgreSQL is ready"
echo ""

# 进入 API 目录并启动服务器
cd "$API_DIR"

echo "🔨 Building and starting API server..."
echo "   Press Ctrl+C to stop"
echo ""
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""

cargo run
