-- Verify app-migrations:20261128182810_add_disputes on sqlite

SELECT
  trade_id,
  reporter_user_id,
  created_at
FROM dispute
WHERE 0;

SELECT CASE WHEN count(*) = 1 THEN 1 ELSE json('dispute is not STRICT') END
FROM pragma_table_list
WHERE name = 'dispute' AND strict = 1;

SELECT CASE WHEN count(*) = 1 THEN 1 ELSE json('dispute.trade_id does not reference trade') END
FROM pragma_foreign_key_list('dispute')
WHERE "from" = 'trade_id' AND "table" = 'trade' AND "to" = 'trade_id';

SELECT CASE WHEN count(*) = 1 THEN 1 ELSE json('dispute.reporter_user_id does not reference user') END
FROM pragma_foreign_key_list('dispute')
WHERE "from" = 'reporter_user_id' AND "table" = 'user' AND "to" = 'user_id';
