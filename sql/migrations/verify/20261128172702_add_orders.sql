-- Verify app-migrations:20261128172702_add_orders on sqlite

SELECT
  order_id,
  user_id,
  item_id,
  type,
  batch_price,
  batch_size,
  total_item_quantity,
  remaining_item_quantity,
  created_at,
  updated_at,
  completed_at,
  cancelled_at
FROM "order"
WHERE 0;
