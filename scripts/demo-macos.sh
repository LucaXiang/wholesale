#!/usr/bin/env bash
# One disposable store for a desktop walkthrough. Never use the caller's database.
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ "$(uname -s)" != Darwin ]]; then
  echo "此演示脚本适用于 macOS。其他平台请按 README 配置测试库。" >&2
  exit 1
fi
export PATH="/opt/homebrew/opt/postgresql@19/bin:/usr/local/opt/postgresql@19/bin:/opt/homebrew/opt/libpq/bin:/usr/local/opt/libpq/bin:$PATH"
command -v psql >/dev/null || { echo "需要 PostgreSQL 客户端，可用 brew install libpq 安装" >&2; exit 1; }
cargo sqlx --version >/dev/null 2>&1 || { echo "需要 sqlx-cli，请参阅 README" >&2; exit 1; }
if command -v postgres >/dev/null && [[ "$(postgres --version)" == *" 19."* ]]; then
  pg="$(dirname "$(command -v postgres)")"
elif [[ "$(uname -m)" == arm64 ]]; then
  cache="$PWD/node_modules/.cache/retail-pg-19.0.0-beta.20"
  pg="$cache/node_modules/@embedded-postgres/darwin-arm64/native/bin"
  if [[ ! -x "$pg/postgres" ]]; then
    echo "下载本机演示用 PostgreSQL 19 到 node_modules/.cache"
    mkdir -p "$cache"
    npm install --prefix "$cache" --ignore-scripts --no-audit --no-fund --no-save \
      @embedded-postgres/darwin-arm64@19.0.0-beta.20
  fi
else
  echo "请安装 PostgreSQL 19 后再运行演示" >&2
  exit 1
fi
# Use a private socket directory and no TCP listener. Set the database URL explicitly
# for every tool, even if a different store is configured in the project .env.
unset PGHOSTADDR PGSERVICE PGSERVICEFILE
export PGPORT=5432
dir="$(mktemp -d /tmp/crab-demo.XXXXXXXX)"
cleanup() {
  if [[ -f "$dir/db/postmaster.pid" ]]; then
    "$pg/pg_ctl" -D "$dir/db" -m fast -w stop >/dev/null || return 1
  fi
  rm -rf -- "$dir"
}
trap cleanup EXIT
trap 'exit 130' INT TERM
echo "正在初始化临时演示数据库。首次加载 PostgreSQL 组件可能需要几分钟。"
"$pg/initdb" -D "$dir/db" -U retail -A trust --encoding=UTF8 --locale=C >/dev/null
"$pg/pg_ctl" -D "$dir/db" -l "$dir/server.log" -o "-h '' -k $dir" -w -t 180 start >/dev/null || {
  tail -20 "$dir/server.log" >&2
  exit 1
}
export DATABASE_URL="postgresql://retail@localhost/postgres?host=$dir"
export JWT_SECRET="$(openssl rand -hex 32)" JWT_EXPIRATION=86400 BOOTSTRAP_ADMIN_PASSWORD="" RUST_LOG=warn
export SERVER_PORT=35382
cargo sqlx migrate run --source api-server/migrations --database-url "$DATABASE_URL"
psql -X -h "$dir" -U retail -p 5432 -d postgres -v ON_ERROR_STOP=1 -1 -f api-server/demo.sql >/dev/null
echo "正在构建螃蟹零售桌面演示版…"
pnpm tauri build --debug --no-sign --bundles app --config '{"identifier":"com.xzy.crab-retail-demo","productName":"crab-retail-demo","app":{"windows":[{"title":"螃蟹零售 · 临时演示店铺","width":1280,"height":820,"minWidth":360,"minHeight":520}]}}'
target="$(cargo metadata --no-deps --format-version 1 | node -pe "JSON.parse(require('fs').readFileSync(0)).target_directory")"
echo "演示店铺 · admin / admin123 · 退出后清除临时数据库"
echo "单罐 6900000000001 · 整箱 6900000000012 · F9 收款"
"$target/debug/bundle/macos/crab-retail-demo.app/Contents/MacOS/crab-retail"
