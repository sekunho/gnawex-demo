-- Deploy app-migrations:20261128172702_add_orders to sqlite

BEGIN IMMEDIATE;

CREATE TABLE "order" (
  order_id                INTEGER PRIMARY KEY,
  user_id                 INTEGER NOT NULL REFERENCES user(user_id),
  item_id                 INTEGER NOT NULL REFERENCES item(item_id),
  type                    TEXT    NOT NULL CHECK (type IN ('buy', 'sell')),
  batch_price             INTEGER NOT NULL CHECK (batch_price > 0),
  batch_size              INTEGER NOT NULL CHECK (batch_size > 0),
  total_item_quantity     INTEGER NOT NULL CHECK (total_item_quantity > 0),
  remaining_item_quantity INTEGER NOT NULL,
  created_at              INTEGER NOT NULL DEFAULT (unixepoch()),
  updated_at              INTEGER,
  completed_at            INTEGER,
  cancelled_at            INTEGER,
  CHECK (total_item_quantity % batch_size = 0),
  CHECK (batch_price * 100 % batch_size = 0),
  CHECK (remaining_item_quantity BETWEEN 0 AND total_item_quantity)
) STRICT;

CREATE INDEX order_item_id_idx ON "order"(item_id);
CREATE INDEX order_user_id_idx ON "order"(user_id);

COMMIT;
