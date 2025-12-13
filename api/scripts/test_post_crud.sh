#!/bin/zsh
set -euo pipefail

# Config
GRPC_ADDR="localhost:50052"
TEST_USER_ID="00000000-0000-0000-0000-000000000001"

# Helper function
say() { echo "\n==== $1 ===="; }

say "CREATE"
CREATED=$(grpcurl -plaintext -d "{
  \"authorId\": \"${TEST_USER_ID}\",
  \"content\": \"Hello from test\",
  \"mediaUrl\": \"\"
}" \
  "${GRPC_ADDR}" post.v1.PostService/Create)

echo "$CREATED"

POST_ID=$(echo "$CREATED" | jq -r '.id')
if [[ -z "$POST_ID" || "$POST_ID" == "null" ]]; then
  echo "FAILED: No post.id returned"
  exit 1
fi
echo "Post ID: $POST_ID"

say "LIST (limit 5)"
grpcurl -plaintext -d "{
  \"userId\": \"${TEST_USER_ID}\",
  \"limit\": 5,
  \"cursor\": \"\"
}" \
  "${GRPC_ADDR}" post.v1.PostService/List

say "GET"
grpcurl -plaintext -d "{
  \"id\": \"${POST_ID}\"
}" \
  "${GRPC_ADDR}" post.v1.PostService/Get

say "DELETE"
grpcurl -plaintext -d "{
  \"id\": \"${POST_ID}\"
}" \
  "${GRPC_ADDR}" post.v1.PostService/Delete

say "GET AGAIN (expect NOT_FOUND)"
set +e
grpcurl -plaintext -d "{
  \"id\": \"${POST_ID}\"
}" \
  "${GRPC_ADDR}" post.v1.PostService/Get
RET=$?
set -e

if [[ $RET -eq 0 ]]; then
  echo "FAILED: Expected NOT_FOUND but got OK"
  exit 1
else
  echo "OK: Not found as expected"
fi

say "DONE SUCCESS"
