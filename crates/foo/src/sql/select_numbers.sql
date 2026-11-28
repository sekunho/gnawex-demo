SELECT
    column1 AS id,
    column2 AS name,
    column3 AS status,
    column4 AS quantity
FROM (VALUES
    (1, 'Alpha', 'Active', 12),
    (2, 'Bravo', 'Pending', 4),
    (3, 'Charlie', 'Archived', 0)
)
