-- Revert app-migrations:00000000000000_init from sqlite

PRAGMA journal_mode = WAL;

BEGIN;

COMMIT;
