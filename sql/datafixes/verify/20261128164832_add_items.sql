-- Verify app-datafixes:20261128164832_add_items on sqlite

SELECT CASE WHEN count(*) = 1010 THEN 1 ELSE json('item count mismatch') END
FROM item;
