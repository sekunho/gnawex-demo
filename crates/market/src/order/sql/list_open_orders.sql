SELECT
    ROUND(CAST(batch_price AS REAL) / batch_size, 2) AS price,
    SUM(remaining_item_quantity) AS quantity
FROM "order"
WHERE item_id = ?1
  AND type = ?2
  AND completed_at IS NULL
  AND cancelled_at IS NULL
GROUP BY batch_price, batch_size
ORDER BY CASE WHEN ?2 = 'buy' THEN -1.0 ELSE 1.0 END * batch_price / batch_size;
