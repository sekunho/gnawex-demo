UPDATE "order"
SET
  cancelled_at = unixepoch(),
  updated_at = unixepoch()
WHERE
  order_id = ?1
  AND user_id = ?2
  AND completed_at IS NULL
  AND cancelled_at IS NULL;
