-- Verify app-migrations:20261128164513_add_items on sqlite

SELECT
  item_id,
  mousehunt_item_id,
  type,
  name,
  slug,
  classification,
  thumbnail,
  mousehunt_wiki_link
FROM item
WHERE 0;

SELECT CASE WHEN count(*) = 1 THEN 1 ELSE json('item is not STRICT') END
FROM pragma_table_list
WHERE name = 'item' AND strict = 1;

SELECT CASE WHEN count(*) = 1 THEN 1 ELSE json('item.mousehunt_item_id is not unique') END
FROM pragma_index_list('item') AS idx
WHERE idx."unique" = 1
  AND (SELECT count(*) FROM pragma_index_info(idx.name)) = 1
  AND (SELECT name FROM pragma_index_info(idx.name)) = 'mousehunt_item_id';
