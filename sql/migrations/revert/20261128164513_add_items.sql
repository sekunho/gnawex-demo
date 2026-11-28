-- Revert app-migrations:20261128164513_add_items from sqlite

BEGIN IMMEDIATE;

DROP TABLE item;

COMMIT;
