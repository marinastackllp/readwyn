//! The Kobo's collections: the tables `Shelf` and `ShelfContent` of the device database
//! (see `docs/devices/kobo.md`). A library shelf is a Kobo collection of the same name.
//!
//! - `Shelf` holds one row for each collection: `Id`, `Name` (the name on the screen),
//!   `InternalName`, `Type`, `CreationDate`, `LastModified`, `LastAccessed`, and the flags
//!   `_IsDeleted`, `_IsVisible`, and `_IsSynced`.
//! - `ShelfContent` holds one row for each book of a collection: `ShelfName` (the
//!   `InternalName` of the collection), `ContentId` (the book's `ContentID`),
//!   `DateModified`, `_IsDeleted`, and `_IsSynced`, with `PRIMARY KEY(ShelfName,
//!   ContentId)`.
//! - A flag is the text `true` or `false`, and reads as the device reads it
//!   ([`crate::device_flag`]). A row with `_IsDeleted` true reads as gone, and so does
//!   each `ShelfContent` row of a deleted collection (`read_memberships`).
//! - The collections of the user have the `Type` `UserTag`, an empty `Type`, or none. The
//!   internal names `Wishlist` and `ReadingList` are collections of the device
//!   ([`is_system_collection`]): Readwyn neither reads nor writes them, in any case. A
//!   library shelf of such a name stays out of Readwyn → Device: the review lists it under
//!   "Left out" with the reason ([`system_collection_reason`]). Device → Readwyn never
//!   takes a book off it.
//!
//! - Every database version from 51 on has the two tables. A database without them is a
//!   layout that Readwyn does not know: the sync reads no collections from it and writes
//!   nothing to it.
//!
//! The schema comes from a copy of the database of the owner's Kobo Libra Colour, which
//! has no collections, so the form of the rows that Readwyn writes is not confirmed on a
//! device.
//!
//! [`crate::write`] writes the rows in the guarded write of the device database, in the
//! transaction of the other changes; the checks before and after the commit read the
//! memberships back. A new collection takes the write time in UTC with `Z` as
//! `CreationDate` and `LastModified` (and as `LastAccessed` if the table has it, from
//! database version 139, firmware 4.4.9298), `_IsDeleted` `false`, and
//! `_IsVisible` `true`, and its `_SyncTime` stays empty. A book that goes into a
//! collection gets a `ShelfContent` row with `_IsDeleted` and `_IsSynced` `false`, or a
//! deleted row of the same book and collection is used again. A book that leaves a
//! collection keeps its row with `_IsDeleted` `true`, as the Kobo marks its own
//! deletions, and a collection that becomes empty stays. A later write finds a collection
//! by its `Name`, and uses its `InternalName`.

use std::collections::{HashMap, HashSet};

use rusqlite::Connection;
use rusqlite::types::ValueRef;
use ryn_device::Membership;

use crate::{KoboDevice, KoboError, device_flag_of, schema};

/// The `Type` of a collection that the user made on some firmware. The device's own
/// migration gives a collection of the user an empty `Type`.
pub const USER_COLLECTION: &str = "UserTag";

/// The internal names of the collections that the device keeps for itself. The device
/// treats them specially,
/// and firmware 4.42 to 4.46 and 5.7 and later delete `ReadingList`.
// Not UI text: the internal names of collections of the device database.
const SYSTEM_COLLECTIONS: [&str; 2] = ["Wishlist", "ReadingList"];

/// True if `name` is the internal name of a collection of the device, in any case.
pub fn is_system_collection(name: &str) -> bool {
    SYSTEM_COLLECTIONS
        .iter()
        .any(|system| system.eq_ignore_ascii_case(name.trim()))
}

/// Why a library shelf of the name `name` does not go to a Kobo
/// ([`is_system_collection`]).
pub fn system_collection_reason(name: &str) -> String {
    ryn_text::text!("kobo-system-collection", name = name)
}

/// The memberships of the collections that the user made, without deleted rows. A
/// membership names the collection by its name on the screen. A row whose collection name
/// or book is not UTF-8, or a row with a value longer than [`crate::MAX_TEXT_BYTES`], is
/// left out: the name and the book are the keys of a write (`docs/security.md`).
pub(crate) fn read_memberships(conn: &Connection) -> Result<Vec<Membership>, KoboError> {
    let mut stmt = conn.prepare(
        "SELECT s.Name, c.ContentId, c._IsDeleted, s._IsDeleted, s.Type, s.InternalName
         FROM ShelfContent c JOIN Shelf s ON s.InternalName = c.ShelfName
         WHERE octet_length(s.Name) <= ?1 AND octet_length(c.ContentId) <= ?1
           AND octet_length(s.InternalName) <= ?1
           AND IFNULL(octet_length(c._IsDeleted), 0) <= ?1
           AND IFNULL(octet_length(s._IsDeleted), 0) <= ?1
           AND IFNULL(octet_length(s.Type), 0) <= ?1
           AND s.Name IS NOT NULL AND c.ContentId IS NOT NULL",
    )?;
    let mut rows = stmt.query([crate::MAX_TEXT_BYTES])?;
    let mut out = Vec::new();
    while let Some(r) = rows.next()? {
        let Some(collection) = schema::exact(r.get_ref(0)?) else {
            continue;
        };
        let Some(content_id) = schema::exact(r.get_ref(1)?) else {
            continue;
        };
        // The flags are at most `MAX_TEXT_BYTES` long, so their copies are small.
        let deleted = device_flag_of(r.get_ref(2)?);
        let shelf_deleted = device_flag_of(r.get_ref(3)?);
        let kind = schema::lossy(r.get_ref(4)?);
        let internal = schema::lossy(r.get_ref(5)?);
        let user = kind
            .as_deref()
            .is_none_or(|k| k.is_empty() || k == USER_COLLECTION)
            && !internal.as_deref().is_some_and(is_system_collection);
        if user && !deleted && !shelf_deleted && !collection.trim().is_empty() {
            out.push(Membership {
                collection,
                content_id,
            });
        }
    }
    out.sort();
    out.dedup();
    Ok(out)
}

/// The state on the device of one collection of a write, found by its name on the screen
/// (`Shelf.Name`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct CollectionState {
    /// True if a row of that name is not deleted.
    pub(crate) live: bool,
    /// The `InternalName` of the first row of that name that is not deleted.
    live_internal: Option<String>,
    /// The `InternalName` of the first row of that name, deleted or not.
    any_internal: Option<String>,
}

impl CollectionState {
    /// The `InternalName` of the collection: the key that `ShelfContent` uses. A row that
    /// is not deleted comes first.
    pub(crate) fn internal_name(&self) -> Option<&str> {
        self.live_internal
            .as_deref()
            .or(self.any_internal.as_deref())
    }

    /// The write used the deleted rows of the collection again: each row is not deleted
    /// now, so the first row gives the `InternalName`.
    pub(crate) fn revive(&mut self) {
        self.live = true;
        self.live_internal = self.any_internal.clone();
    }

    /// The write made the collection with `internal` as its `InternalName`.
    pub(crate) fn make(&mut self, internal: &str) {
        self.live = true;
        self.live_internal = Some(internal.to_owned());
        self.any_internal.get_or_insert_with(|| internal.to_owned());
    }
}

/// The state on the device of each collection of `names` (names on the screen). A name
/// without a row is not in the map. One scan of `Shelf` reads them all: the table has no
/// index of `Name`, so a query for each collection would read the whole table again for
/// each one, and a write of 15,000 collections ran past the time of a write
/// (`docs/security.md`). An `InternalName` that is not UTF-8 or is longer than
/// [`crate::MAX_TEXT_BYTES`] is no `InternalName`.
pub(crate) fn collection_states(
    conn: &Connection,
    names: &HashSet<&str>,
) -> Result<HashMap<String, CollectionState>, KoboError> {
    let mut states: HashMap<String, CollectionState> = HashMap::new();
    if names.is_empty() {
        return Ok(states);
    }
    // SQLite works out the flag ([`crate::device_flag_sql`]), so a long value is not copied.
    let mut stmt = conn.prepare(&format!(
        "SELECT Name, {},
                CASE WHEN octet_length(InternalName) <= ?1 THEN InternalName END
         FROM Shelf",
        crate::device_flag_sql("_IsDeleted")
    ))?;
    let mut rows = stmt.query([crate::MAX_TEXT_BYTES])?;
    while let Some(r) = rows.next()? {
        // A name that is not text is no name of a collection of a write.
        let ValueRef::Text(name) = r.get_ref(0)? else {
            continue;
        };
        let Some(name) = std::str::from_utf8(name).ok().filter(|n| names.contains(n)) else {
            continue;
        };
        let live = schema::integer(r.get_ref(1)?) != Some(1);
        let internal = schema::exact(r.get_ref(2)?);
        let state = states.entry(name.to_owned()).or_default();
        if let Some(internal) = internal {
            if live && state.live_internal.is_none() {
                state.live_internal = Some(internal.clone());
            }
            state.any_internal.get_or_insert(internal);
        }
        state.live |= live;
    }
    Ok(states)
}

/// The names of `names` that a row of `Shelf` has as its `Id` or its `InternalName`: a new
/// collection of such a name cannot take its name as these keys. One scan of `Shelf` reads
/// them all, as in [`collection_states`]: the table has no index of `InternalName`. A key
/// that is not UTF-8 or is longer than [`crate::MAX_TEXT_BYTES`] is no key of a name.
pub(crate) fn taken_keys(
    conn: &Connection,
    names: &HashSet<&str>,
) -> Result<HashSet<String>, KoboError> {
    let mut taken = HashSet::new();
    if names.is_empty() {
        return Ok(taken);
    }
    let mut stmt = conn.prepare(
        "SELECT CASE WHEN octet_length(Id) <= ?1 THEN Id END,
                CASE WHEN octet_length(InternalName) <= ?1 THEN InternalName END
         FROM Shelf",
    )?;
    let mut rows = stmt.query([crate::MAX_TEXT_BYTES])?;
    while let Some(r) = rows.next()? {
        for column in 0..2 {
            if let Some(key) = schema::exact(r.get_ref(column)?)
                && names.contains(key.as_str())
            {
                taken.insert(key);
            }
        }
    }
    Ok(taken)
}

impl KoboDevice {
    /// The books in the collections that the user made on the device. `None` if the
    /// device database has no collection tables (a firmware without collections), or if
    /// they do not read: a view, a table that computes its values or lacks columns. The
    /// sync then leaves the collections out with a note ([`KoboDevice::left_out`]).
    pub fn read_collections(&self) -> Result<Option<Vec<Membership>>, KoboError> {
        let (conn, schema) = self.open_checked()?;
        if !schema.collections().readable {
            return Ok(None);
        }
        Ok(Some(read_memberships(&conn)?))
    }
}

#[cfg(test)]
#[path = "collections_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "collections_many_collections_tests.rs"]
mod many_collections_tests;
