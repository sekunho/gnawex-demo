SELECT
  user_id,
  username,
  password_hash
FROM user
WHERE username = ?1
