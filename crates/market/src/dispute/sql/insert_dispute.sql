INSERT INTO dispute (trade_id, reporter_user_id)
SELECT t.trade_id, ?2
FROM trade t
JOIN "order" bo ON bo.order_id = t.buy_order_id
JOIN "order" so ON so.order_id = t.sell_order_id
WHERE t.trade_id = ?1
  AND ?2 IN (bo.user_id, so.user_id)
  AND (t.buyer_received_at IS NULL OR t.seller_received_at IS NULL)
ON CONFLICT (trade_id) DO NOTHING;
