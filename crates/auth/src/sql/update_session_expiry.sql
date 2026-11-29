UPDATE session
SET expires_at = batch.column2
FROM (VALUES {values}) AS batch
WHERE session.token_hash = batch.column1
