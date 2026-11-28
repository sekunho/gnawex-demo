-- Deploy app-migrations:20261126141900_auth to sqlite
-- requires: 00000000000000_init

BEGIN IMMEDIATE;

CREATE TABLE user (
  user_id       INTEGER PRIMARY KEY,
  hunter_snuid  TEXT    NOT NULL,
  username      TEXT    NOT NULL UNIQUE,
  password_hash TEXT    NOT NULL,
  created_at    INTEGER NOT NULL DEFAULT (unixepoch()),
  verified_at   INTEGER
) STRICT;

CREATE UNIQUE INDEX idx_user_hunter_snuid_verified
  ON user(hunter_snuid)
  WHERE verified_at IS NOT NULL;

CREATE TABLE session (
  token_hash BLOB    PRIMARY KEY,
  user_id    INTEGER NOT NULL REFERENCES user(user_id) ON DELETE CASCADE,
  created_at INTEGER NOT NULL,
  expires_at INTEGER NOT NULL
) STRICT;

CREATE INDEX session_user_id_idx ON session(user_id);

CREATE TABLE verification_code (
  user_id    INTEGER PRIMARY KEY REFERENCES user(user_id) ON DELETE CASCADE,
  code       TEXT    NOT NULL,
  created_at INTEGER NOT NULL DEFAULT (unixepoch()),
  expires_at INTEGER NOT NULL
) STRICT;

COMMIT;
