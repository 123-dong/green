done
done
#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(dirname "$0")"

function run_test_script() {
    local script="$1"
    echo -e "\n==============================="
    echo "Running $script"
    echo "==============================="
    if [ -f "$SCRIPT_DIR/$script" ]; then
        bash "$SCRIPT_DIR/$script" || { echo "❌ $script FAILED"; exit 1; }
        echo "✅ $script PASSED"
    else
        echo "❌ Script $script not found, skipping."
    fi
}

# Chạy test cho từng service (unit test)
for SERVICE in auth post user; do
    SERVICE_DIR="$SCRIPT_DIR/../services/$SERVICE"
    if [ -f "$SERVICE_DIR/Cargo.toml" ]; then
        echo -e "\n==============================="
        echo "Running unit tests for $SERVICE"
        echo "==============================="
        (cd "$SERVICE_DIR" && cargo test) || { echo "❌ Unit test $SERVICE FAILED"; exit 1; }
        echo "✅ Unit test $SERVICE PASSED"
    else
        echo "❌ No Cargo.toml found for $SERVICE, skipping."
    fi
done

# Chạy các script kiểm thử API
run_test_script "test_user_crud.sh"
run_test_script "test_post_crud.sh"

echo -e "\n🎉 Tất cả kiểm thử dịch vụ và API đã hoàn thành thành công."
