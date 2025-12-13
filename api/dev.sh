#!/bin/zsh
set -e  # stop if any command fails

echo "[user] running..."
cargo run -p user
echo "[user] done..."

echo "[auth] running..."
cargo run -p auth
echo "[auth] done..."
