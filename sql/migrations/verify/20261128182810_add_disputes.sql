-- Verify app-migrations:20261128182810_add_disputes on sqlite

SELECT
  trade_id,
  reporter_user_id,
  created_at
FROM dispute
WHERE 0;
