UPDATE "order"
SET remaining_item_quantity = ?2,
    completed_at = CASE WHEN ?2 = 0 THEN unixepoch() END,
    updated_at = unixepoch()
WHERE order_id = ?1;
