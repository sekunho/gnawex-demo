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

SELECT CASE WHEN count(*) = 1 THEN 1 ELSE json('order is not STRICT') END
FROM pragma_table_list
WHERE name = 'order' AND strict = 1;

SELECT CASE WHEN count(*) = 1 THEN 1 ELSE json('order.user_id does not reference user') END
FROM pragma_foreign_key_list('order')
WHERE "from" = 'user_id' AND "table" = 'user' AND "to" = 'user_id';

SELECT CASE WHEN count(*) = 1 THEN 1 ELSE json('order.item_id does not reference item') END
FROM pragma_foreign_key_list('order')
WHERE "from" = 'item_id' AND "table" = 'item' AND "to" = 'item_id';

SELECT CASE WHEN count(*) = 2 THEN 1 ELSE json('order indexes missing') END
FROM pragma_index_list('order')
WHERE name IN ('order_item_id_idx', 'order_user_id_idx');
