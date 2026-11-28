-- Verify app-migrations:20261128180829_add_trades on sqlite

SELECT
  trade_id,
  buy_order_id,
  sell_order_id,
  item_quantity,
  total_price,
  buyer_received_at,
  seller_received_at,
  created_at
FROM trade
WHERE 0;
