SELECT *
FROM (
    SELECT
        *,
        SUM(remaining_item_quantity) OVER (ORDER BY created_at, order_id) AS running_quantity
    FROM "order"
    WHERE user_id <> ?1
      AND item_id = ?2
      AND type = ?3
      AND batch_price = ?4
      AND batch_size = ?5
      AND completed_at IS NULL
      AND cancelled_at IS NULL
)
WHERE running_quantity - remaining_item_quantity < ?6
ORDER BY created_at, order_id;
