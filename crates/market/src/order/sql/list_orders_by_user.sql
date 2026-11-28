SELECT
    o.*,
    i.name AS item_name
FROM "order" o
JOIN item i ON i.item_id = o.item_id
WHERE o.user_id = ?1
ORDER BY o.created_at DESC, o.order_id DESC;
