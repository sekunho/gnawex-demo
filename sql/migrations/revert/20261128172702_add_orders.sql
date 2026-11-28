-- Revert app-migrations:20261128172702_add_orders from sqlite

BEGIN IMMEDIATE;

DROP TABLE "order";

COMMIT;
