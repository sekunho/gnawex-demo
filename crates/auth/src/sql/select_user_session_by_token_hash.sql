SELECT
  s.user_id,
  s.created_at,
  s.expires_at,
  u.username
FROM session AS s
INNER JOIN user AS u ON s.user_id = u.user_id
WHERE s.token_hash = ?1
