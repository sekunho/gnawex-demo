-- Verify app-migrations:20261126141900_auth on sqlite

SELECT
  user_id,
  hunter_snuid,
  username,
  password_hash,
  created_at,
  verified_at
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

SELECT CASE WHEN count(*) = 1 THEN 1 ELSE json('session does not cascade on user delete') END
FROM pragma_foreign_key_list('session')
WHERE "table" = 'user' AND on_delete = 'CASCADE';

SELECT CASE WHEN count(*) = 1 THEN 1 ELSE json('verification_code does not cascade on user delete') END
FROM pragma_foreign_key_list('verification_code')
WHERE "table" = 'user' AND on_delete = 'CASCADE';
