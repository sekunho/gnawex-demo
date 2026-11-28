BEGIN IMMEDIATE;

DELETE FROM "order"
WHERE user_id IN (SELECT user_id FROM user WHERE username LIKE 'test\_%' ESCAPE '\');

INSERT OR IGNORE INTO user (hunter_snuid, username, password_hash, verified_at) VALUES
  ('9000000000000001', 'test_alice', '$argon2id$v=19$m=19456,t=2,p=1$Z25hd2V4ZGV2c2VlZHNhbHQ$20y8cJiOwpS/n6e4dVomqcQ4t1dh53eJREl1uC315fA', unixepoch()),
  ('9000000000000002', 'test_bob', '$argon2id$v=19$m=19456,t=2,p=1$Z25hd2V4ZGV2c2VlZHNhbHQ$20y8cJiOwpS/n6e4dVomqcQ4t1dh53eJREl1uC315fA', unixepoch()),
  ('9000000000000003', 'test_carol', '$argon2id$v=19$m=19456,t=2,p=1$Z25hd2V4ZGV2c2VlZHNhbHQ$20y8cJiOwpS/n6e4dVomqcQ4t1dh53eJREl1uC315fA', unixepoch());

WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 10)
INSERT OR IGNORE INTO user (hunter_snuid, username, password_hash, verified_at)
SELECT
  printf('9100000000%06d', i),
  printf('test_hunter%02d', i),
  '$argon2id$v=19$m=19456,t=2,p=1$Z25hd2V4ZGV2c2VlZHNhbHQ$20y8cJiOwpS/n6e4dVomqcQ4t1dh53eJREl1uC315fA',
  unixepoch()
FROM n;

WITH RECURSIVE
  n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 12),
  o AS (
    SELECT
      item.item_id,
      n.i,
      CASE WHEN n.i <= 6 THEN 'buy' ELSE 'sell' END AS type,
      CASE (n.i - 1) % 6 + 1 WHEN 4 THEN 4 WHEN 6 THEN 5 ELSE 1 END AS batch_size,
      item.item_id * 37 % 200 + 10 AS base,
      (CASE (n.i - 1) % 6 + 1 WHEN 1 THEN 1 WHEN 2 THEN 1 WHEN 3 THEN 2 WHEN 4 THEN 3 WHEN 5 THEN 4 ELSE 5 END) * (CASE WHEN n.i <= 6 THEN -1 ELSE 1 END) AS offset,
      (item.item_id + n.i * 7) % 20 + 1 AS batches
    FROM item, n
  )
INSERT INTO "order" (user_id, item_id, type, batch_price, batch_size, total_item_quantity, remaining_item_quantity)
SELECT
  (SELECT user_id FROM user WHERE username = printf('test_hunter%02d', (o.item_id + o.i) % 10 + 1)),
  o.item_id,
  o.type,
  (o.base + o.offset) * o.batch_size + (o.batch_size > 1),
  o.batch_size,
  o.batches * o.batch_size,
  CASE WHEN o.i IN (2, 8) THEN (o.batches + 1) / 2 * o.batch_size ELSE o.batches * o.batch_size END
FROM o;

COMMIT;
