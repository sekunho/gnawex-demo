-- Revert app-migrations:20261129004732_add_open_orders_partial_index from sqlite

BEGIN IMMEDIATE;

DROP INDEX order_open_book_idx;

COMMIT;
