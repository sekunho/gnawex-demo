-- Verify app-migrations:20261126141900_auth on sqlite

SELECT
  user_id,
  username,
  password_hash,
  created_at
FROM user
WHERE 0;
SELECT
  token_hash,
  user_id,
  created_at,
  expires_at
FROM session
WHERE 0;
SELECT
  user_id,
  code,
  created_at,
  expires_at
FROM verification_code
WHERE 0;
