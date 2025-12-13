#!/bin/zsh
set -euo pipefail

[[ -f .env ]] || { echo "Missing .env"; exit 1 }
set -a; source .env; set +a

: "${CONTAINER_ID:?Missing CONTAINER_ID}"
: "${POSTGRES_USER:?Missing POSTGRES_USER}"
: "${POSTGRES_DB:?Missing POSTGRES_DB}"

echo "Resetting database '$POSTGRES_DB'..."

psqlc=(docker exec -i "$CONTAINER_ID" psql -U "$POSTGRES_USER")

# Recreate DB
"${psqlc[@]}" -d postgres <<SQL
DROP DATABASE IF EXISTS "$POSTGRES_DB" WITH (FORCE);
CREATE DATABASE "$POSTGRES_DB";
SQL

# Schema
"${psqlc[@]}" -d "$POSTGRES_DB" <<SQL
CREATE EXTENSION IF NOT EXISTS "pgcrypto";

CREATE TABLE users (
  id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  email text NOT NULL UNIQUE,
  name text,
  password text DEFAULT '',
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now()
);

CREATE OR REPLACE FUNCTION update_updated_at()
RETURNS TRIGGER AS \$\$
BEGIN
   NEW.updated_at = now();
   RETURN NEW;
END;
\$\$ LANGUAGE plpgsql;

CREATE TRIGGER trigger_updated_at
BEFORE UPDATE ON users
FOR EACH ROW EXECUTE FUNCTION update_updated_at();

INSERT INTO users (email, password)
VALUES
  ('alan@example.com', '123'),
  ('bep@example.com', '123');
SQL

echo "Done."
