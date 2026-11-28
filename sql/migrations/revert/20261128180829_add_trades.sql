-- Revert app-migrations:20261128180829_add_trades from sqlite

BEGIN IMMEDIATE;

DROP TABLE trade;

COMMIT;
