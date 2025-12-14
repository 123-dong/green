#!/usr/bin/env zsh
set -e

export NO_COLOR=1
mkdir -p logs

wait_port() {
  local port=$1
  while ! nc -z localhost "$port"; do
    sleep 1
  done
}

cargo run -p auth > logs/auth.log 2>&1 &
wait_port 3001

cargo run -p user > logs/user.log 2>&1 &
wait_port 50051

cargo run -p gateway > logs/gateway.log 2>&1 &
wait_port 8386

wait
