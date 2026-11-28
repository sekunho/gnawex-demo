INSERT INTO user (username, password_hash, hunter_snuid)
VALUES (?1, ?2, ?3)
RETURNING user_id
