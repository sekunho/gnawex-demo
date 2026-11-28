UPDATE trade
SET
  buyer_received_at
  = CASE WHEN bo.user_id = ?2 THEN unixepoch() ELSE trade.buyer_received_at END,
  seller_received_at
  = CASE WHEN so.user_id = ?2 THEN unixepoch() ELSE trade.seller_received_at END
FROM "order" AS bo, "order" AS so
WHERE
  trade.trade_id = ?1
  AND bo.order_id = trade.buy_order_id
  AND so.order_id = trade.sell_order_id
  AND (
    (bo.user_id = ?2 AND trade.buyer_received_at IS NULL)
    OR (so.user_id = ?2 AND trade.seller_received_at IS NULL)
  );
