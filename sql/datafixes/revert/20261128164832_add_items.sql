-- Revert app-datafixes:20261128164832_add_items from sqlite

BEGIN IMMEDIATE;

DELETE FROM item;

COMMIT;
