-- Deploy app-migrations:20261128164513_add_items to sqlite

BEGIN IMMEDIATE;

CREATE TABLE item (
  item_id INTEGER PRIMARY KEY,
  mousehunt_item_id INTEGER NOT NULL UNIQUE,
  type TEXT NOT NULL,
  name TEXT NOT NULL,
  slug TEXT NOT NULL,
  classification TEXT NOT NULL,
  thumbnail TEXT NOT NULL,
  mousehunt_wiki_link TEXT
) STRICT;

COMMIT;
