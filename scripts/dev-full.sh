#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/.."
exec node scripts/dev.js full "$@"
