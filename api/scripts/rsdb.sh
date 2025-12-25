#!/bin/zsh
set -euo pipefail

[[ -f .env ]] || { echo "Missing .env"; exit 1 }
set -a; source .env; set +a

: "${CONTAINER_ID:?Missing CONTAINER_ID}"
: "${POSTGRES_USER:?Missing POSTGRES_USER}"
: "${POSTGRES_DB:?Missing POSTGRES_DB}"

echo "Resetting database '$POSTGRES_DB'..."

docker exec -i "$CONTAINER_ID" \
  psql -U "$POSTGRES_USER" -d "$POSTGRES_DB" <<'SQL'

DROP SCHEMA IF EXISTS public CASCADE;
CREATE SCHEMA public;
CREATE EXTENSION IF NOT EXISTS "pgcrypto";

-- ==================================================
-- TABLES
-- ==================================================

CREATE TABLE users (
  id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  sub text UNIQUE NOT NULL,
  email text UNIQUE NOT NULL,
  nickname text UNIQUE,
  avatar text,
  created_at timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE posts (
  id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  src_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  content text NOT NULL DEFAULT '',
  media_url text,
  created_at timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE follows (
  src_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  target_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  created_at timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (src_id, target_id)
);

-- ==================================================
-- TRIGGERS (USER INVARIANTS)
-- ==================================================

-- default avatar (RoboHash)
CREATE OR REPLACE FUNCTION set_default_avatar()
RETURNS trigger AS $$
BEGIN
  IF NEW.avatar IS NULL OR NEW.avatar = '' THEN
    NEW.avatar :=
      'https://robohash.org/' || NEW.id || '?size=256x256';
  END IF;
  RETURN NEW;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER trg_set_default_avatar
BEFORE INSERT ON users
FOR EACH ROW
EXECUTE FUNCTION set_default_avatar();

-- random nickname
CREATE OR REPLACE FUNCTION gen_random_nickname()
RETURNS trigger AS $$
BEGIN
  IF NEW.nickname IS NULL OR NEW.nickname = '' THEN
    NEW.nickname :=
      'user_' || substr(md5(gen_random_uuid()::text), 1, 8);
  END IF;
  RETURN NEW;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER trg_gen_random_nickname
BEFORE INSERT ON users
FOR EACH ROW
EXECUTE FUNCTION gen_random_nickname();

-- auto follow rules
-- - self follow
-- - follow seed users (trừ seed)
CREATE OR REPLACE FUNCTION follow_on_user_create()
RETURNS trigger AS $$
BEGIN
  INSERT INTO follows (src_id, target_id)
  VALUES (NEW.id, NEW.id)
  ON CONFLICT DO NOTHING;

  IF NEW.sub NOT IN ('d1','d2','d3') THEN
    INSERT INTO follows (src_id, target_id)
    SELECT NEW.id, u.id
    FROM users u
    WHERE u.sub IN ('d1','d2','d3')
    ON CONFLICT DO NOTHING;
  END IF;

  RETURN NEW;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER trg_follow_on_user_create
AFTER INSERT ON users
FOR EACH ROW
EXECUTE FUNCTION follow_on_user_create();

-- ==================================================
-- SEED DATA (DEMO / UI)
-- ==================================================

-- seed users
INSERT INTO users (sub, email, nickname, avatar) VALUES
('d1','funny@loco.com','oa6','https://dl.ops.kgvn.garenanow.com/H5/skinreview/12812/avatar.jpg'),
('d2','zata@loco.com','wan1','https://lienquan.garena.vn/wp-content/uploads/2024/05/de6c9c3fd4c4a6faa9d49124d72d0a145ec66697a07151.jpg'),
('d3','dolia@loco.com','do1','https://lienquan.garena.vn/wp-content/uploads/2024/07/15900s.jpg');

-- seed posts
INSERT INTO posts (src_id, content, media_url)
SELECT id, 'My heart and actions are utterly unclouded!',
       'https://cdn.anisearch.com/images/character/cover/61/61099_400.webp'
FROM users WHERE sub = 'd1';

INSERT INTO posts (src_id, content)
SELECT id, 'Zata ok ok'
FROM users WHERE sub = 'd2';

INSERT INTO posts (src_id, content, media_url)
SELECT id, 'Zata yes sir',
       'https://lienquan.garena.vn/wp-content/uploads/2024/05/iconf30f58d64f6de018d472a24497b8e8475ef414dc8c8931.png'
FROM users WHERE sub = 'd2';

INSERT INTO posts (src_id, content, media_url)
SELECT id, 'Dolia first post',
       'https://lienquan.garena.vn/wp-content/uploads/2024/07/15901.jpg'
FROM users WHERE sub = 'd3';

-- ==================================================
-- INDEXES
-- ==================================================

CREATE INDEX idx_posts_src_created_at
  ON posts(src_id, created_at DESC);

CREATE INDEX idx_follows_src_id
  ON follows(src_id);

CREATE INDEX idx_follows_target_id
  ON follows(target_id);

SQL

echo "Reset complete."
