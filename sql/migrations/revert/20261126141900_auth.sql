-- Revert app-migrations:20261126141900_auth from sqlite

BEGIN;

DROP TABLE verification_code;
DROP TABLE session;
DROP TABLE user;

COMMIT;
