// SPDX-License-Identifier: AGPL-3.0-or-later

//! Collections, the smart lists (favourites, in progress, finished, every
//! document) and watched folders (PLAN.md Phase 9).

use std::path::{Path, PathBuf};

use kitab_core::CollectionSort;
use rusqlite::{OptionalExtension, params};

use crate::codec::format_from_str;
use crate::documents::{DocumentId, RecentEntry};
use crate::{MAX_META_CHARS, Result, Store};

/// A row in `collections`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CollectionId(pub i64);

/// A collection and how many documents it holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Collection {
    pub id: CollectionId,
    pub name: String,
    pub count: u32,
    pub folder: Option<PathBuf>,
    pub sort: CollectionSort,
    pub descending: bool,
}

/// Which documents a library list shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shelf {
    /// Every document the library knows, opened or found in a watched folder.
    All,
    Favourites,
    /// Started and not finished.
    InProgress,
    Finished,
    Collection(CollectionId),
}

/// The most documents a list returns.
pub const MAX_SHELF: usize = 2_000;

impl Store {
    pub fn collections(&self) -> Result<Vec<Collection>> {
        let mut stmt = self.conn.prepare_cached(
            "SELECT c.id, c.name, count(i.document_id), c.folder, c.sort_by, c.descending
             FROM collections c LEFT JOIN collection_items i ON i.collection_id = c.id
             GROUP BY c.id ORDER BY c.name COLLATE NOCASE",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(Collection {
                id: CollectionId(r.get(0)?),
                name: r.get(1)?,
                count: r.get::<_, i64>(2)?.max(0) as u32,
                folder: r.get::<_, Option<String>>(3)?.map(PathBuf::from),
                sort: r.get::<_, i64>(4)?.into(),
                descending: r.get(5)?,
            })
        })?;
        Ok(rows.collect::<std::result::Result<_, _>>()?)
    }

    /// A new collection, or the one already called `name` (any case).
    pub fn create_collection(&mut self, name: &str) -> Result<CollectionId> {
        let name: String = name.trim().chars().take(MAX_META_CHARS).collect();
        if let Some(id) = self
            .conn
            .prepare_cached("SELECT id FROM collections WHERE name = ?1")?
            .query_row([&name], |r| r.get(0))
            .optional()?
        {
            return Ok(CollectionId(id));
        }
        let now = self.now_ms();
        self.conn
            .prepare_cached("INSERT INTO collections (name, created_at) VALUES (?1, ?2)")?
            .execute(params![name, now])?;
        Ok(CollectionId(self.conn.last_insert_rowid()))
    }

    /// Reuse a link to this path, or create a distinct collection even when its
    /// folder shares a name with an existing collection.
    pub fn create_linked_collection(
        &mut self,
        name: &str,
        folder: &Path,
        docs: &[DocumentId],
    ) -> Result<CollectionId> {
        let folder = folder
            .to_str()
            .ok_or(crate::Error::Corrupt("folder path"))?;
        let now = self.now_ms();
        let tx = self.conn.transaction()?;
        let id = tx
            .query_row(
                "SELECT id FROM collections WHERE folder = ?1",
                [folder],
                |r| r.get(0),
            )
            .optional()?;
        let id = match id {
            Some(id) => id,
            None => {
                let base: String = name.trim().chars().take(MAX_META_CHARS - 24).collect();
                for n in 1u64.. {
                    let name = if n == 1 {
                        base.clone()
                    } else {
                        format!("{base} ({n})")
                    };
                    let inserted = tx.execute(
                        "INSERT INTO collections (name, created_at, folder) VALUES (?1, ?2, ?3)
                         ON CONFLICT(name) DO NOTHING",
                        params![name, now, folder],
                    )?;
                    if inserted == 1 {
                        break;
                    }
                }
                tx.last_insert_rowid()
            }
        };
        Self::replace_folder_members(&tx, CollectionId(id), docs, now)?;
        tx.commit()?;
        Ok(CollectionId(id))
    }

    pub fn set_collection_sort(
        &mut self,
        id: CollectionId,
        sort: CollectionSort,
        descending: bool,
    ) -> Result<()> {
        self.conn.execute(
            "UPDATE collections SET sort_by = ?2, descending = ?3 WHERE id = ?1",
            params![id.0, sort as i64, descending],
        )?;
        Ok(())
    }

    pub fn collection_sort(&self, id: CollectionId) -> Result<(CollectionSort, bool)> {
        Ok(self.conn.query_row(
            "SELECT sort_by, descending FROM collections WHERE id = ?1",
            [id.0],
            |r| Ok((r.get::<_, i64>(0)?.into(), r.get(1)?)),
        )?)
    }

    /// Apply a complete scan as one transaction. Explicitly added memberships
    /// survive when a file disappears from the folder.
    pub fn sync_linked_collection(
        &mut self,
        id: CollectionId,
        folder: &Path,
        docs: &[DocumentId],
    ) -> Result<bool> {
        let now = self.now_ms();
        let tx = self.conn.transaction()?;
        let matches = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM collections WHERE id = ?1 AND folder = ?2)",
            params![id.0, folder.to_string_lossy()],
            |r| r.get::<_, bool>(0),
        )?;
        if !matches {
            return Ok(false);
        }
        let changed = Self::replace_folder_members(&tx, id, docs, now)?;
        tx.commit()?;
        Ok(changed)
    }

    fn replace_folder_members(
        tx: &rusqlite::Transaction<'_>,
        id: CollectionId,
        docs: &[DocumentId],
        now: i64,
    ) -> Result<bool> {
        let previous = {
            let mut stmt = tx.prepare_cached(
                "SELECT document_id FROM collection_items WHERE collection_id = ?1 AND from_folder",
            )?;
            let rows = stmt.query_map([id.0], |r| r.get::<_, i64>(0).map(DocumentId))?;
            rows.collect::<std::result::Result<std::collections::HashSet<_>, _>>()?
        };
        let current: std::collections::HashSet<_> = docs.iter().copied().collect();
        if previous == current {
            return Ok(false);
        }
        let mut add = tx.prepare_cached(
            "INSERT INTO collection_items
                (collection_id, document_id, added_at, from_folder, manual)
             VALUES (?1, ?2, ?3, 1, 0)
             ON CONFLICT(collection_id, document_id) DO UPDATE SET from_folder = 1",
        )?;
        for doc in current.difference(&previous) {
            add.execute(params![id.0, doc.0, now])?;
        }
        let mut remove = tx.prepare_cached(
            "DELETE FROM collection_items WHERE collection_id = ?1 AND document_id = ?2 AND NOT manual",
        )?;
        let mut unlink = tx.prepare_cached(
            "UPDATE collection_items SET from_folder = 0 WHERE collection_id = ?1 AND document_id = ?2",
        )?;
        for doc in previous.difference(&current) {
            remove.execute(params![id.0, doc.0])?;
            unlink.execute(params![id.0, doc.0])?;
        }
        Ok(true)
    }

    pub fn rename_collection(&mut self, id: CollectionId, name: &str) -> Result<()> {
        let name: String = name.trim().chars().take(MAX_META_CHARS).collect();
        self.conn
            .prepare_cached("UPDATE collections SET name = ?1 WHERE id = ?2")?
            .execute(params![name, id.0])?;
        Ok(())
    }

    /// Delete a collection; its documents stay in the library.
    pub fn delete_collection(&mut self, id: CollectionId) -> Result<()> {
        self.conn
            .prepare_cached("DELETE FROM collections WHERE id = ?1")?
            .execute([id.0])?;
        Ok(())
    }

    /// Put a document in a collection (`true`) or take it out.
    pub fn set_in_collection(
        &mut self,
        collection: CollectionId,
        doc: DocumentId,
        inside: bool,
    ) -> Result<()> {
        if inside {
            let now = self.now_ms();
            self.conn
                .prepare_cached(
                    "INSERT INTO collection_items (collection_id, document_id, added_at)
                     VALUES (?1, ?2, ?3)
                     ON CONFLICT(collection_id, document_id) DO UPDATE SET manual = 1",
                )?
                .execute(params![collection.0, doc.0, now])?;
        } else {
            let tx = self.conn.transaction()?;
            tx.execute(
                "DELETE FROM collection_items WHERE collection_id = ?1 AND document_id = ?2 AND NOT from_folder",
                params![collection.0, doc.0],
            )?;
            tx.execute(
                "UPDATE collection_items SET manual = 0 WHERE collection_id = ?1 AND document_id = ?2",
                params![collection.0, doc.0],
            )?;
            tx.commit()?;
        }
        Ok(())
    }

    /// The collections a document is in.
    pub fn collections_of(&self, doc: DocumentId) -> Result<Vec<CollectionId>> {
        self.document_collections(doc, false)
    }

    /// The collections the user added this document to explicitly.
    pub fn manual_collections_of(&self, doc: DocumentId) -> Result<Vec<CollectionId>> {
        self.document_collections(doc, true)
    }

    fn document_collections(&self, doc: DocumentId, manual: bool) -> Result<Vec<CollectionId>> {
        let mut stmt = self.conn.prepare_cached(
            "SELECT collection_id FROM collection_items WHERE document_id = ?1 AND (NOT ?2 OR manual)",
        )?;
        let rows = stmt.query_map(params![doc.0, manual], |r| Ok(CollectionId(r.get(0)?)))?;
        Ok(rows.collect::<std::result::Result<_, _>>()?)
    }

    /// Collection ordering is applied before the display limit by the caller.
    pub fn collection_documents(&self, id: CollectionId) -> Result<Vec<RecentEntry>> {
        self.shelf_with_limit(Shelf::Collection(id), -1)
    }

    /// The documents on a shelf, most recently opened first (never-opened
    /// ones after, by title).
    pub fn shelf(&self, shelf: Shelf) -> Result<Vec<RecentEntry>> {
        self.shelf_with_limit(shelf, MAX_SHELF as i64)
    }

    fn shelf_with_limit(&self, shelf: Shelf, limit: i64) -> Result<Vec<RecentEntry>> {
        let (filter, arg) = match shelf {
            Shelf::All => ("1", 0),
            Shelf::Favourites => ("d.favourite = 1", 0),
            Shelf::InProgress => (
                "rs.progress > 0.0 AND rs.progress < 0.995 AND d.finished_at IS NULL",
                0,
            ),
            Shelf::Finished => ("(d.finished_at IS NOT NULL OR rs.progress >= 0.995)", 0),
            Shelf::Collection(c) => (
                "d.id IN (SELECT document_id FROM collection_items WHERE collection_id = ?2)",
                c.0,
            ),
        };
        let sql = format!(
            "SELECT d.id, d.path, d.title, d.author, d.format, rs.progress,
                    coalesce(d.last_opened_at, 0), d.missing, d.favourite
             FROM documents d
             LEFT JOIN reading_state rs ON rs.document_id = d.id
             WHERE {filter} AND (?2 = ?2)
             ORDER BY d.last_opened_at IS NULL, d.last_opened_at DESC,
                      coalesce(d.title, d.path) COLLATE NOCASE
             LIMIT ?1"
        );
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map(params![limit, arg], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, Option<String>>(2)?,
                r.get::<_, Option<String>>(3)?,
                r.get::<_, String>(4)?,
                r.get::<_, Option<f64>>(5)?,
                r.get::<_, i64>(6)?,
                r.get::<_, bool>(7)?,
                r.get::<_, bool>(8)?,
            ))
        })?;
        let mut out = Vec::new();
        for row in rows {
            let (id, path, title, author, format, progress, last, missing, favourite) = row?;
            out.push(RecentEntry {
                id: DocumentId(id),
                path: PathBuf::from(path),
                title,
                author,
                format: format_from_str(&format)?,
                progress: progress.map(|p| (p as f32).clamp(0.0, 1.0)),
                last_opened_at: last,
                favourite,
                missing,
            });
        }
        Ok(out)
    }

    /// Whether a document is a favourite.
    pub fn is_favourite(&self, doc: DocumentId) -> Result<bool> {
        Ok(self
            .conn
            .prepare_cached("SELECT favourite FROM documents WHERE id = ?1")?
            .query_row([doc.0], |r| r.get::<_, bool>(0))
            .optional()?
            .unwrap_or(false))
    }

    pub fn watched_folders(&self) -> Result<Vec<PathBuf>> {
        let mut stmt = self
            .conn
            .prepare_cached("SELECT path FROM watched_folders ORDER BY path")?;
        let rows = stmt.query_map([], |r| Ok(PathBuf::from(r.get::<_, String>(0)?)))?;
        Ok(rows.collect::<std::result::Result<_, _>>()?)
    }

    pub fn watch_folder(&mut self, path: &Path) -> Result<()> {
        let now = self.now_ms();
        self.conn
            .prepare_cached(
                "INSERT OR IGNORE INTO watched_folders (path, added_at) VALUES (?1, ?2)",
            )?
            .execute(params![path.to_string_lossy(), now])?;
        Ok(())
    }

    /// Stop watching a folder, and let go of the documents only it brought
    /// in: ones under it that were never opened, aren't favourites, aren't
    /// in a collection and aren't under another watched folder. Documents
    /// you've used stay. Returns how many left the library. Files on disk
    /// are never touched.
    pub fn unwatch_folder(&mut self, path: &Path) -> Result<usize> {
        let tx = self.conn.transaction()?;
        tx.prepare_cached("DELETE FROM watched_folders WHERE path = ?1")?
            .execute([path.to_string_lossy()])?;
        let others: Vec<String> = {
            let mut stmt = tx.prepare_cached("SELECT path FROM watched_folders")?;
            let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
            rows.collect::<std::result::Result<_, _>>()?
        };
        let candidates: Vec<(i64, String)> = {
            let mut stmt = tx.prepare_cached(
                "SELECT d.id, d.path FROM documents d
                 WHERE d.last_opened_at IS NULL AND d.favourite = 0
                   AND NOT EXISTS (SELECT 1 FROM collection_items c WHERE c.document_id = d.id)",
            )?;
            let rows = stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))?;
            rows.collect::<std::result::Result<_, _>>()?
        };
        let mut removed = 0;
        {
            let mut del = tx.prepare_cached("DELETE FROM documents WHERE id = ?1")?;
            for (id, doc) in candidates {
                let doc = Path::new(&doc);
                if doc.starts_with(path) && !others.iter().any(|o| doc.starts_with(o)) {
                    removed += del.execute([id])?;
                }
            }
        }
        tx.commit()?;
        Ok(removed)
    }
}
