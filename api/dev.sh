#!/usr/bin/env zsh
set -e

export NO_COLOR=1
mkdir -p logs

pids=()

cleanup() {
  echo "stopping services..."
  for pid in $pids; do
    kill "$pid" 2>/dev/null || true
  done
  wait 2>/dev/null || true
  exit 0
}

trap cleanup INT TERM

wait_port() {
  local port=$1
  while ! nc -z localhost "$port"; do
    sleep 0.5
  done
}

cargo run -p auth > logs/auth.log 2>&1 &
pids+=($!)
wait_port 3001

cargo run -p user > logs/user.log 2>&1 &
pids+=($!)
wait_port 50051

# cargo run -p post > logs/post.log 2>&1 &
# pids+=($!)
# wait_port 50052

cargo run -p gateway > logs/gateway.log 2>&1 &
pids+=($!)
wait_port 3333

wait
