use ryn_text::text;
use std::collections::HashMap;

use parking_lot::Mutex;
use ryn_api::smart::{MAX_SMART_SHELVES, MAX_SMART_VALUE, name_key, name_taken};
use ryn_api::{
    ApiError, ApiResult, BookId, Filter, LibraryId, SmartField, SmartPreview, SmartRules,
    SmartShelf, Timestamp,
};
use ryn_covers as covers;
use ryn_host::reading::MAX_SHELF_NAME;
use ryn_host::store::{append, store_error};
use ryn_store::{Event, SmartSql, Store, smart_sql};

use crate::LibraryListHost;

const HOUR: i64 = 3_600_000;

type Counted = (u64, Timestamp, Vec<SmartShelf>);

#[derive(Default)]
pub(crate) struct KnownSmartShelves(Mutex<HashMap<LibraryId, Counted>>);

/// Each query of one hour has the same answer, so the counts can stay for that hour.
fn rule_time(now: Timestamp) -> Timestamp {
    Timestamp(now.0 - now.0.rem_euclid(HOUR))
}

fn name_is_taken() -> ApiError {
    ApiError::invalid(text!("core-smart-shelf-exists"))
}

/// A smart shelf reaches no reading service, so a status name is a good name for it.
fn check_name(name: &str) -> ApiResult<&str> {
    let name = name.trim();
    if name.is_empty() {
        return Err(ApiError::invalid(text!("core-smart-needs-name")));
    }
    if name.len() > MAX_SHELF_NAME {
        return Err(ApiError::invalid(text!("core-smart-name-too-long")));
    }
    Ok(name)
}

/// A rule of a newer app can have any text.
fn check_size(rules: &SmartRules) -> ApiResult<()> {
    let long = |text: &str| text.len() > MAX_SMART_VALUE;
    let too_long = rules
        .rules
        .iter()
        .any(|r| long(r.field.as_str()) || long(r.condition.as_str()) || long(&r.value));
    if rules.rules.len() > ryn_api::smart::MAX_SMART_RULES
        || too_long
        || long(rules.matching.as_str())
    {
        return Err(ApiError::invalid(text!("core-smart-rules-too-long")));
    }
    Ok(())
}

impl dyn LibraryListHost + '_ {
    fn rules_sql(
        &self,
        library: &LibraryId,
        rules: &[&SmartRules],
        now: Timestamp,
    ) -> ApiResult<Vec<SmartSql>> {
        let uses_genre = rules
            .iter()
            .any(|r| r.rules.iter().any(|rule| rule.field == SmartField::Genre));
        let genres = uses_genre.then(|| self.book_genres(library)).transpose()?;
        let books_of = |genre: &str| -> Vec<BookId> {
            genres
                .iter()
                .flat_map(|genres| genres.iter())
                .filter(|(_, g)| g.id() == genre)
                .map(|(book, _)| *book)
                .collect()
        };
        Ok(rules.iter().map(|r| smart_sql(r, now, &books_of)).collect())
    }

    /// An ID that the library does not have matches no book.
    pub fn chosen_smart_sql(
        &self,
        library: &LibraryId,
        filter: &Filter,
    ) -> ApiResult<Option<SmartSql>> {
        if filter.smart_shelves.is_empty() {
            return Ok(None);
        }
        let (shelves, now) = self.with_store(library, |store| {
            let shelves = store.cache().smart_shelves().map_err(store_error)?;
            Ok((shelves, rule_time(store.now())))
        })?;
        let chosen: Vec<&SmartRules> = shelves
            .iter()
            .filter(|s| filter.smart_shelves.contains(&s.id))
            .take(MAX_SMART_SHELVES)
            .map(|s| &s.rules)
            .collect();
        Ok(Some(SmartSql::any_of(
            self.rules_sql(library, &chosen, now)?,
        )))
    }

    pub fn counted_smart_shelves(&self, library: &LibraryId) -> ApiResult<Vec<SmartShelf>> {
        let (version, now, mut shelves) = self.with_store(library, |store| {
            let shelves = store.cache().smart_shelves().map_err(store_error)?;
            Ok((store.version(), rule_time(store.now()), shelves))
        })?;
        if shelves.is_empty() {
            return Ok(shelves);
        }
        if let Some((at, time, known)) =
            self.library_list_fields().known_smart.0.lock().get(library)
            && (*at, *time) == (version, now)
        {
            return Ok(known.clone());
        }
        let rules: Vec<&SmartRules> = shelves.iter().map(|s| &s.rules).collect();
        let sql = self.rules_sql(library, &rules, now)?;
        let counts = self.with_store(library, |store| {
            store.cache().smart_counts(&sql).map_err(store_error)
        })?;
        for (shelf, count) in shelves.iter_mut().zip(counts) {
            shelf.count = count;
        }
        self.library_list_fields()
            .known_smart
            .0
            .lock()
            .insert(library.clone(), (version, now, shelves.clone()));
        Ok(shelves)
    }

    pub fn preview_rules(
        &self,
        library: &LibraryId,
        rules: &SmartRules,
    ) -> ApiResult<SmartPreview> {
        check_size(rules)?;
        let now = self.with_store(library, |store| Ok(rule_time(store.now())))?;
        let sql = self.rules_sql(library, &[rules], now)?.remove(0);
        let (count, mut books) = self.with_store(library, |store| {
            store
                .cache()
                .smart_preview(&sql, store.blobs())
                .map_err(store_error)
        })?;
        covers::add_thumbnails(
            &self.paths().cover_thumbs(library, covers::GRID),
            ryn_api::book_rows_mut(&mut books),
            self.known_thumbs(),
        );
        Ok(SmartPreview { count, books })
    }

    pub fn save_smart(
        &self,
        library: &LibraryId,
        id: Option<&str>,
        name: &str,
        rules: &SmartRules,
    ) -> ApiResult<SmartShelf> {
        let name = check_name(name)?;
        check_size(rules)?;
        if !rules.can_save() {
            return Err(ApiError::invalid(text!("core-smart-needs-rule")));
        }
        self.with_store(library, |store| {
            let cache = store.cache();
            let shelves = cache.smart_shelves().map_err(store_error)?;
            let others = cache.names("shelves").map_err(store_error)?;
            let others = others.iter().map(|v| v.value.as_str());
            if name_taken(name, others, &shelves, id) {
                return Err(name_is_taken());
            }
            let old = id.and_then(|id| shelves.iter().find(|s| s.id == id));
            if id.is_some() && old.is_none() {
                return Err(ApiError::not_found(text!("core-smart-gone")));
            }
            if id.is_none() && shelves.len() >= MAX_SMART_SHELVES {
                return Err(ApiError::invalid(text!("core-smart-too-many")));
            }
            let id = id.map_or_else(
                || uuid::Uuid::new_v4().hyphenated().to_string(),
                str::to_owned,
            );
            let shelf = SmartShelf {
                id: id.clone(),
                name: name.to_owned(),
                rules: rules.clone(),
                count: 0,
            };
            if old.is_none_or(|old| old.name != name || old.rules != *rules) {
                append(
                    store,
                    vec![Event::SmartShelfSet {
                        id,
                        name: name.to_owned(),
                        rules: rules.clone(),
                    }],
                )?;
            }
            Ok(shelf)
        })
    }

    pub fn drop_smart(&self, library: &LibraryId, id: &str) -> ApiResult<()> {
        self.with_store(library, |store| {
            let shelves = store.cache().smart_shelves().map_err(store_error)?;
            if !shelves.iter().any(|s| s.id == id) {
                return Ok(());
            }
            append(store, vec![Event::SmartShelfRemoved { id: id.to_owned() }])
        })
    }
}

pub fn rename_in_rules(store: &Store, shelf: &str, name: &str) -> ApiResult<Vec<Event>> {
    let cache = store.cache();
    let by_hand = cache.names("shelves").map_err(store_error)?;
    if !by_hand.iter().any(|other| other.value == shelf) {
        return Ok(Vec::new());
    }
    let mut events = Vec::new();
    for mut smart in cache.smart_shelves().map_err(store_error)? {
        let mut renamed = false;
        for rule in &mut smart.rules.rules {
            if rule.field == SmartField::Shelf && rule.value == shelf {
                rule.value = name.to_owned();
                renamed = true;
            }
        }
        if renamed {
            events.push(Event::SmartShelfSet {
                id: smart.id,
                name: smart.name,
                rules: smart.rules,
            });
        }
    }
    Ok(events)
}

pub fn check_not_smart(store: &Store, shelf: &str) -> ApiResult<()> {
    let key = name_key(shelf);
    let shelves = store.cache().smart_shelves().map_err(store_error)?;
    if !shelves.iter().any(|s| name_key(&s.name) == key) {
        return Ok(());
    }
    // A sync can bring a shelf by hand with the name of a smart shelf.
    let shelf = ryn_api::smart::shelf_name(shelf);
    let by_hand = store.cache().names("shelves").map_err(store_error)?;
    if by_hand
        .iter()
        .any(|other| Some(&other.value) == shelf.as_ref())
    {
        return Ok(());
    }
    Err(ApiError::invalid(text!("core-smart-name-taken")))
}
