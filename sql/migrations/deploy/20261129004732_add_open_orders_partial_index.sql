-- Deploy app-migrations:20261129004732_add_open_orders_partial_index to sqlite

BEGIN IMMEDIATE;

CREATE INDEX order_open_book_idx ON "order" (
  item_id, type, batch_price, batch_size, created_at, order_id
)
WHERE completed_at IS NULL AND cancelled_at IS NULL;

COMMIT;
