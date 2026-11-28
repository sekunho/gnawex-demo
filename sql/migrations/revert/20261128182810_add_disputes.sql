-- Revert app-migrations:20261128182810_add_disputes from sqlite

BEGIN IMMEDIATE;

DROP TABLE dispute;

COMMIT;
