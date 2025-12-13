
#!/usr/bin/env bash
set -euo pipefail

USER_HOST="localhost:50051"

function print_section() {
  echo -e "\n==============================="
  echo "$1"
  echo "==============================="
}

# Health check
print_section "HEALTH CHECK USER SERVICE"
grpcurl -plaintext $USER_HOST list user.v1.UserService > /dev/null || { echo "❌ Không kết nối được UserService"; exit 1; }
echo "✅ Kết nối UserService thành công"

# Create user
print_section "CREATE USER"
RANDOM_ID=$(uuidgen)
EMAIL="user_${RANDOM_ID}@example.com"
PASSWORD=$(uuidgen | cut -c1-12)
USER_JSON=$(grpcurl -plaintext -d "{\"email\": \"$EMAIL\",\"password\": \"$PASSWORD\"}" $USER_HOST user.v1.UserService.Create)
echo "$USER_JSON"
USER_ID=$(echo "$USER_JSON" | sed -n 's/.*"id": "\([^"]*\)".*/\1/p')
if [ -z "$USER_ID" ]; then
  echo "❌ Không lấy được user_id sau khi tạo user"; exit 1;
fi
echo "User ID: $USER_ID"

# Get user
print_section "GET USER"
GET_USER_JSON=$(grpcurl -plaintext -d "{\"id\": \"$USER_ID\"}" $USER_HOST user.v1.UserService.Get)
echo "$GET_USER_JSON"
if ! echo "$GET_USER_JSON" | grep -q "$EMAIL"; then
  echo "❌ Không lấy được thông tin user vừa tạo"; exit 1;
fi

# List users
print_section "LIST USERS"
LIST_USERS_JSON=$(grpcurl -plaintext -d "{}" $USER_HOST user.v1.UserService.List)
echo "$LIST_USERS_JSON"

# Update user
print_section "UPDATE USER"
UPDATED_EMAIL="updated_${EMAIL}"
UPDATE_USER_JSON=$(grpcurl -plaintext -d "{\"id\": \"$USER_ID\",\"email\": \"$UPDATED_EMAIL\"}" $USER_HOST user.v1.UserService.Update)
echo "$UPDATE_USER_JSON"

# Get updated user
print_section "GET UPDATED USER"
GET_UPDATED_USER_JSON=$(grpcurl -plaintext -d "{\"id\": \"$USER_ID\"}" $USER_HOST user.v1.UserService.Get)
echo "$GET_UPDATED_USER_JSON"
if ! echo "$GET_UPDATED_USER_JSON" | grep -q "$UPDATED_EMAIL"; then
  echo "❌ Không cập nhật được email user"; exit 1;
fi

# Delete user
print_section "DELETE USER"
DELETE_USER_JSON=$(grpcurl -plaintext -d "{\"id\": \"$USER_ID\"}" $USER_HOST user.v1.UserService.Delete)
echo "$DELETE_USER_JSON"

# Get after delete (should fail)
print_section "GET AFTER DELETE (should fail)"
set +e
GET_DELETED_USER_JSON=$(grpcurl -plaintext -d "{\"id\": \"$USER_ID\"}" $USER_HOST user.v1.UserService.Get)
RET=$?
set -e
if [ $RET -ne 0 ]; then
  echo "✅ User đã bị xoá đúng như mong đợi."
else
  echo "❌ User vẫn còn tồn tại sau khi xoá!"; exit 1;
fi

echo -e "\n✅ Full CRUD user test completed"
