UPDATE "order"
SET
  remaining_item_quantity = batch.column2,
  completed_at = CASE WHEN batch.column2 = 0 THEN unixepoch() END,
  updated_at = unixepoch()
FROM (VALUES {values}) AS batch
WHERE "order".order_id = batch.column1;
