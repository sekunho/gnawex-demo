SELECT
    t.*,
    i.item_id,
    i.name AS item_name,
    CASE WHEN t.buy_order_id = ?1 THEN t.buy_order_id ELSE t.sell_order_id END AS order_id,
    CASE WHEN t.buy_order_id = ?1 THEN 'buy' ELSE 'sell' END AS order_type,
    CASE WHEN t.buy_order_id = ?1 THEN su.username ELSE bu.username END AS counterparty_username,
    CASE WHEN t.buy_order_id = ?1 THEN su.hunter_snuid ELSE bu.hunter_snuid END AS counterparty_hunter_snuid,
    EXISTS (SELECT 1 FROM dispute d WHERE d.trade_id = t.trade_id) AS disputed
FROM trade t
JOIN "order" bo ON bo.order_id = t.buy_order_id
JOIN "order" so ON so.order_id = t.sell_order_id
JOIN user bu ON bu.user_id = bo.user_id
JOIN user su ON su.user_id = so.user_id
JOIN item i ON i.item_id = bo.item_id
WHERE t.buy_order_id = ?1
   OR t.sell_order_id = ?1
ORDER BY t.created_at, t.trade_id;
