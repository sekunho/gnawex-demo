INSERT INTO "order" (
    user_id,
    item_id,
    type,
    batch_price,
    batch_size,
    total_item_quantity,
    remaining_item_quantity,
    completed_at
)
VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, CASE WHEN ?7 = 0 THEN unixepoch() END)
RETURNING order_id;
