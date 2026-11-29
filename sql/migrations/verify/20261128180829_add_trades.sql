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

SELECT CASE WHEN count(*) = 1 THEN 1 ELSE json('trade is not STRICT') END
FROM pragma_table_list
WHERE name = 'trade' AND strict = 1;

SELECT CASE WHEN count(*) = 2 THEN 1 ELSE json('trade order references missing') END
FROM pragma_foreign_key_list('trade')
WHERE "from" IN ('buy_order_id', 'sell_order_id') AND "table" = 'order' AND "to" = 'order_id';

SELECT CASE WHEN count(*) = 2 THEN 1 ELSE json('trade indexes missing') END
FROM pragma_index_list('trade')
WHERE name IN ('trade_buy_order_id_idx', 'trade_sell_order_id_idx');
