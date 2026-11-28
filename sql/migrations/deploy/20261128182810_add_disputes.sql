-- Deploy app-migrations:20261128182810_add_disputes to sqlite

BEGIN IMMEDIATE;

CREATE TABLE dispute (
  trade_id         INTEGER PRIMARY KEY REFERENCES trade(trade_id),
  reporter_user_id INTEGER NOT NULL REFERENCES user(user_id),
  created_at       INTEGER NOT NULL DEFAULT (unixepoch())
) STRICT;

COMMIT;
