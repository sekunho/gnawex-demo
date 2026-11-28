SELECT
  o.*,
  i.name AS item_name
FROM "order" AS o
INNER JOIN item AS i ON o.item_id = i.item_id
WHERE o.user_id = ?1
ORDER BY o.created_at DESC, o.order_id DESC;
