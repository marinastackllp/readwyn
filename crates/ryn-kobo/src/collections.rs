use std::collections::{HashMap, HashSet};

use rusqlite::Connection;
use rusqlite::types::ValueRef;
use ryn_device::Membership;

use crate::{KoboDevice, KoboError, device_flag_of, schema};

/// Only some firmware writes it: the device's own migration gives a collection of the user an empty
/// `Type`.
pub const USER_COLLECTION: &str = "UserTag";

/// Firmware 4.42 to 4.46 and 5.7 and later delete `ReadingList`.
// Not UI text: the internal names of collections of the device database.
const SYSTEM_COLLECTIONS: [&str; 2] = ["Wishlist", "ReadingList"];

pub fn is_system_collection(name: &str) -> bool {
    SYSTEM_COLLECTIONS
        .iter()
        .any(|system| system.eq_ignore_ascii_case(name.trim()))
}

pub fn system_collection_reason(name: &str) -> String {
    ryn_text::text!("kobo-system-collection", name = name)
}

fn is_user_collection(kind: ValueRef<'_>, internal: ValueRef<'_>) -> bool {
    schema::lossy(kind).is_none_or(|k| k.is_empty() || k == USER_COLLECTION)
        && !schema::lossy(internal).is_some_and(|name| is_system_collection(&name))
}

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
        let deleted = device_flag_of(r.get_ref(2)?);
        let shelf_deleted = device_flag_of(r.get_ref(3)?);
        let user = is_user_collection(r.get_ref(4)?, r.get_ref(5)?);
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

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct CollectionState {
    pub(crate) live: bool,
    live_internal: Option<String>,
    any_internal: Option<String>,
}

impl CollectionState {
    pub(crate) fn internal_name(&self) -> Option<&str> {
        self.live_internal
            .as_deref()
            .or(self.any_internal.as_deref())
    }

    pub(crate) fn revive(&mut self) {
        self.live = true;
        self.live_internal = self.any_internal.clone();
    }

    pub(crate) fn make(&mut self, internal: &str) {
        self.live = true;
        self.live_internal = Some(internal.to_owned());
        self.any_internal.get_or_insert_with(|| internal.to_owned());
    }
}

/// One scan for all names: `Shelf` has no index of `Name`, and a query for each of 15,000
/// collections ran past the time of a write.
pub(crate) fn collection_states(
    conn: &Connection,
    names: &HashSet<&str>,
) -> Result<HashMap<String, CollectionState>, KoboError> {
    let mut states: HashMap<String, CollectionState> = HashMap::new();
    if names.is_empty() {
        return Ok(states);
    }
    let mut stmt = conn.prepare(&format!(
        "SELECT Name, {}, InternalName, Type FROM Shelf
         WHERE octet_length(InternalName) <= ?1
           AND IFNULL(octet_length(_IsDeleted), 0) <= ?1
           AND IFNULL(octet_length(Type), 0) <= ?1",
        crate::device_flag_sql("_IsDeleted")
    ))?;
    let mut rows = stmt.query([crate::MAX_TEXT_BYTES])?;
    while let Some(r) = rows.next()? {
        let ValueRef::Text(name) = r.get_ref(0)? else {
            continue;
        };
        let Some(name) = std::str::from_utf8(name).ok().filter(|n| names.contains(n)) else {
            continue;
        };
        let live = schema::integer(r.get_ref(1)?) != Some(1);
        let Some(internal) = schema::exact(r.get_ref(2)?) else {
            continue;
        };
        if !is_user_collection(r.get_ref(3)?, r.get_ref(2)?) {
            continue;
        }
        let state = states.entry(name.to_owned()).or_default();
        if live && state.live_internal.is_none() {
            state.live_internal = Some(internal.clone());
        }
        state.any_internal.get_or_insert(internal);
        state.live |= live;
    }
    Ok(states)
}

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
