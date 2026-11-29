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

SELECT CASE WHEN count(*) = 3 THEN 1 ELSE json('auth tables are not STRICT') END
FROM pragma_table_list
WHERE name IN ('user', 'session', 'verification_code') AND strict = 1;

SELECT CASE WHEN count(*) = 1 THEN 1 ELSE json('user.username is not unique') END
FROM pragma_index_list('user') AS idx
WHERE idx."unique" = 1
  AND (SELECT count(*) FROM pragma_index_info(idx.name)) = 1
  AND (SELECT name FROM pragma_index_info(idx.name)) = 'username';

SELECT CASE WHEN count(*) = 1 THEN 1 ELSE json('idx_user_hunter_snuid_verified missing') END
FROM pragma_index_list('user')
WHERE name = 'idx_user_hunter_snuid_verified' AND "unique" = 1 AND partial = 1;

SELECT CASE WHEN count(*) = 1 THEN 1 ELSE json('session_user_id_idx missing') END
FROM pragma_index_list('session')
WHERE name = 'session_user_id_idx';
