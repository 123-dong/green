#!/bin/zsh
set -euo pipefail

[[ -f .env ]] || { echo "Missing .env"; exit 1 }
set -a; source .env; set +a

: "${CONTAINER_ID:?Missing CONTAINER_ID}"
: "${POSTGRES_USER:?Missing POSTGRES_USER}"
: "${POSTGRES_DB:?Missing POSTGRES_DB}"

echo "Resetting database '$POSTGRES_DB'..."

docker exec -i "$CONTAINER_ID" psql -U "$POSTGRES_USER" -d "$POSTGRES_DB" <<'SQL'

DROP SCHEMA IF EXISTS public CASCADE;
CREATE SCHEMA public;
CREATE EXTENSION IF NOT EXISTS "pgcrypto";

CREATE TABLE users (
  id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  sub text UNIQUE,
  email text NOT NULL UNIQUE,
  name text NOT NULL DEFAULT '',
  password text DEFAULT '',
  created_at timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE posts (
  id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  author_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  content text NOT NULL DEFAULT '',
  media_url text DEFAULT '',
  created_at timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE follows (
  src_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  target_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  created_at timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (src_id, target_id)
);

CREATE OR REPLACE FUNCTION follow_self() RETURNS trigger AS $$
BEGIN
  INSERT INTO follows (src_id, target_id) VALUES (NEW.id, NEW.id)
  ON CONFLICT DO NOTHING;
  RETURN NEW;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER trg_follow_self
AFTER INSERT ON users
FOR EACH ROW
EXECUTE FUNCTION follow_self();

INSERT INTO users (sub, email, name, password) VALUES
('user1', 'alice@example.com', 'Alice', 'alicepass'),
('user2', 'bob@example.com', 'Bob', 'bobpass'),
('user3', 'charlie@example.com', 'Charlie', 'charliepass');

INSERT INTO posts (author_id, content) 
SELECT id, 'Hello world!' FROM users WHERE name = 'Alice';
INSERT INTO posts (author_id, content) 
SELECT id, 'Alice''s second post' FROM users WHERE name = 'Alice';
INSERT INTO posts (author_id, content) 
SELECT id, 'This is Bob''s post' FROM users WHERE name = 'Bob';
INSERT INTO posts (author_id, content) 
SELECT id, 'Bob''s second post' FROM users WHERE name = 'Bob';
INSERT INTO posts (author_id, content) 
SELECT id, 'Charlie''s first post' FROM users WHERE name = 'Charlie';

CREATE INDEX idx_posts_author_created_at ON posts(author_id, created_at DESC);
CREATE INDEX idx_follows_src_id ON follows(src_id);

SQL

echo "Reset complete."
