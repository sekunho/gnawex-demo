-- Deploy app-migrations:20261128180829_add_trades to sqlite

BEGIN IMMEDIATE;

CREATE TABLE trade (
  trade_id           INTEGER PRIMARY KEY,
  buy_order_id       INTEGER NOT NULL REFERENCES "order"(order_id),
  sell_order_id      INTEGER NOT NULL REFERENCES "order"(order_id),
  item_quantity      INTEGER NOT NULL CHECK (item_quantity > 0),
  total_price        INTEGER NOT NULL CHECK (total_price > 0),
  buyer_received_at  INTEGER,
  seller_received_at INTEGER,
  created_at         INTEGER NOT NULL DEFAULT (unixepoch()),
  CHECK (buy_order_id <> sell_order_id)
) STRICT;

CREATE INDEX trade_buy_order_id_idx ON trade(buy_order_id);
CREATE INDEX trade_sell_order_id_idx ON trade(sell_order_id);

COMMIT;
