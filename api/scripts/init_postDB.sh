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

-- ============
-- Tables
-- ============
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
  follower uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  followee uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  created_at timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (follower, followee),
  CHECK (follower <> followee)
);

-- ============
-- Seed
-- ============
INSERT INTO users (email, name) VALUES
  ('alan@example.com', 'Alan'),
  ('bep@example.com', 'Bep')
ON CONFLICT DO NOTHING;

INSERT INTO follows (follower, followee)
SELECT u1.id, u2.id
FROM users u1
JOIN users u2 ON u2.email='bep@example.com'
WHERE u1.email='alan@example.com'
ON CONFLICT DO NOTHING;

INSERT INTO posts (author_id, content, media_url)
SELECT id, 'Hello world!', 'https://example.com/image1.png'
FROM users WHERE email='alan@example.com'
ON CONFLICT DO NOTHING;

INSERT INTO posts (author_id, content)
SELECT id, 'Second post'
FROM users WHERE email='bep@example.com'
ON CONFLICT DO NOTHING;

-- ============
-- Indexes
-- ============
CREATE INDEX idx_posts_author ON posts(author_id);
CREATE INDEX idx_follows_from ON follows(follower);
CREATE INDEX idx_follows_to ON follows(followee);

SQL

echo "Reset complete."
