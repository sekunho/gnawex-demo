-- Verify app-migrations:20261129004732_add_open_orders_partial_index on sqlite

SELECT order_id
FROM "order" INDEXED BY order_open_book_idx
WHERE
  item_id = 0
  AND completed_at IS NULL
  AND cancelled_at IS NULL;
