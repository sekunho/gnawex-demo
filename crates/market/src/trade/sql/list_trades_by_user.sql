WITH my_orders AS (
  SELECT order_id FROM "order"
  WHERE user_id = ?1
)

SELECT
  t.*,
  i.item_id,
  i.name AS item_name,
  CASE WHEN bo.user_id = ?1 THEN t.buy_order_id ELSE t.sell_order_id END
    AS order_id,
  CASE WHEN bo.user_id = ?1 THEN 'buy' ELSE 'sell' END AS order_type,
  CASE WHEN bo.user_id = ?1 THEN su.username ELSE bu.username END
    AS counterparty_username,
  CASE WHEN bo.user_id = ?1 THEN su.hunter_snuid ELSE bu.hunter_snuid END
    AS counterparty_hunter_snuid,
  exists(
    SELECT 1 FROM dispute AS d
    WHERE d.trade_id = t.trade_id
  ) AS disputed
FROM trade AS t
INNER JOIN "order" AS bo ON t.buy_order_id = bo.order_id
INNER JOIN "order" AS so ON t.sell_order_id = so.order_id
INNER JOIN user AS bu ON bo.user_id = bu.user_id
INNER JOIN user AS su ON so.user_id = su.user_id
INNER JOIN item AS i ON bo.item_id = i.item_id
WHERE
  t.buy_order_id IN (SELECT order_id FROM my_orders)
  OR t.sell_order_id IN (SELECT order_id FROM my_orders)
ORDER BY t.created_at DESC, t.trade_id DESC;
