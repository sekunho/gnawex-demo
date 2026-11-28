-- Verify app-migrations:00000000000000_init on sqlite

BEGIN;

SELECT
  CASE
    WHEN journal_mode = 'wal' THEN 1
    ELSE json('invalid')
  END
FROM pragma_journal_mode;

ROLLBACK;
