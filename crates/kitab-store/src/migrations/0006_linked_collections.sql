-- SPDX-License-Identifier: AGPL-3.0-or-later
ALTER TABLE collections ADD COLUMN folder TEXT;
ALTER TABLE collections ADD COLUMN sort_by INTEGER NOT NULL DEFAULT 3;
ALTER TABLE collections ADD COLUMN descending INTEGER NOT NULL DEFAULT 1;
ALTER TABLE collection_items ADD COLUMN from_folder INTEGER NOT NULL DEFAULT 0;
ALTER TABLE collection_items ADD COLUMN manual INTEGER NOT NULL DEFAULT 1;

CREATE UNIQUE INDEX collections_folder ON collections (folder) WHERE folder IS NOT NULL;
