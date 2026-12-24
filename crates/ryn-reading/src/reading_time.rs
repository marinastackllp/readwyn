use std::collections::HashMap;
use std::io;
use std::path::Path;
use std::sync::Arc;

use parking_lot::{Mutex, RwLock};
use ryn_api::reading_time::{pages_per_minute, seconds_for, words_per_minute};
use ryn_api::{
    ApiResult, BookId, ComicBook, LibraryId, ReaderBook, ReadingPosition, ReadingStatus, TimeLeft,
    Timestamp,
};
use ryn_host::store::{append, reading_state, store_error};
use ryn_reader::ReaderDoc;
use ryn_store::Event;
use serde::{Deserialize, Serialize};

use crate::ReadingHost;

pub use ryn_api::reading_time::average_reader_seconds;

pub(crate) const IDLE_LIMIT_SECONDS: i64 = 5 * 60;
pub(crate) const WRITE_EVERY_SECONDS: i64 = 10 * 60;
/// In words per minute. A faster move is a skim or a jump; a slower one is a pause.
pub(crate) const SAMPLE_RANGE: std::ops::RangeInclusive<f64> = 50.0..=1000.0;
/// In pages per minute.
pub(crate) const COMIC_SAMPLE_RANGE: std::ops::RangeInclusive<f64> = 0.5..=30.0;

/// The spine index and the canonical-text offset.
type Place = (usize, u32);

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SessionOwner {
    ThisMac,
    Mac(String),
}

mod session {
    use super::*;

    #[derive(Debug)]
    pub struct Session {
        /// The start of the time that is not written yet.
        pub(super) started: Timestamp,
        pub(super) last: Timestamp,
        pub(super) place: Place,
        pub(super) stored: bool,
        pub(super) private: bool,
        pub(super) millis: i64,
        pub(super) sample_words: u64,
        pub(super) sample_millis: i64,
        pub(super) comic: bool,
        pub(super) sample_pages: u64,
        pub(super) ended: bool,
    }

    impl Session {
        pub(super) fn new(now: Timestamp, place: Place, comic: bool) -> Session {
            Session {
                started: now,
                last: now,
                place,
                stored: false,
                private: false,
                millis: 0,
                sample_words: 0,
                sample_millis: 0,
                comic,
                sample_pages: 0,
                ended: false,
            }
        }
    }

    pub type SessionKey = (SessionOwner, LibraryId, BookId);

    #[derive(Debug, Clone, Copy, Serialize, Deserialize)]
    pub struct Away {
        pub(super) place: Place,
        pub(super) stored: bool,
        #[serde(skip)]
        pub(super) private: bool,
        pub(super) comic: bool,
        /// The time up to which the session is counted, not always the time of the drop.
        pub(super) at: Timestamp,
    }
}

#[cfg(any(test, feature = "test-support"))]
pub use session::{Away, Session, SessionKey};
#[cfg(not(any(test, feature = "test-support")))]
pub(crate) use session::{Away, Session, SessionKey};

const AWAY_LIFETIME_MS: i64 = 24 * 60 * 60 * 1000;

/// A page turn holds the lock of its session from the read to the update, so a close waits for it.
#[derive(Default)]
pub struct Sessions {
    live: Mutex<HashMap<SessionKey, Arc<Mutex<Session>>>>,
    away: Mutex<HashMap<SessionKey, Away>>,
    unsaved: Mutex<HashMap<(LibraryId, BookId), Vec<Event>>>,
    /// Each end of a session holds it for reading from the moment that the session leaves `live`
    /// until its time is written.
    /// The release takes it for writing before it drains `live`, so no time comes after the
    /// libraries went.
    finishing: RwLock<()>,
    #[cfg(any(test, feature = "test-support"))]
    pub pauses: SessionPauses,
}

impl Sessions {
    fn take_unsaved(&self, library: &LibraryId, book: BookId) -> Vec<Event> {
        self.unsaved
            .lock()
            .remove(&(library.clone(), book))
            .unwrap_or_default()
    }

    fn keep_unsaved(&self, library: &LibraryId, book: BookId, records: Vec<Event>) {
        if records.is_empty() {
            return;
        }
        self.unsaved
            .lock()
            .entry((library.clone(), book))
            .or_default()
            .extend(records);
    }

    fn give_back(
        &self,
        library: &LibraryId,
        book: BookId,
        record: Event,
        session: &Mutex<Session>,
    ) {
        let mut session = session.lock();
        match record {
            Event::ReadingTimeRecorded {
                started,
                seconds,
                sample_words,
                sample_seconds,
                sample_pages,
                ..
            } if !session.ended => {
                session.started = started;
                session.millis += seconds as i64 * 1000;
                session.sample_words += sample_words;
                session.sample_millis += sample_seconds as i64 * 1000;
                session.sample_pages += sample_pages;
            }
            record => self.keep_unsaved(library, book, vec![record]),
        }
    }

    fn of_library(&self, library: &LibraryId) -> Vec<Arc<Mutex<Session>>> {
        self.live
            .lock()
            .iter()
            .filter(|((_, open, _), _)| open == library)
            .map(|(_, session)| session.clone())
            .collect()
    }

    fn get_or_resume(
        &self,
        key: &SessionKey,
        now: &dyn Fn() -> Timestamp,
    ) -> Option<Arc<Mutex<Session>>> {
        let mut live = self.live.lock();
        if let Some(session) = live.get(key) {
            return Some(session.clone());
        }
        let away = {
            let now = now();
            let mut away = self.away.lock();
            away.retain(|_, a| now.0 - a.at.0 < AWAY_LIFETIME_MS);
            away.remove(key)?
        };
        let mut session = Session::new(away.at, away.place, away.comic);
        session.stored = away.stored;
        session.private = away.private;
        let session = Arc::new(Mutex::new(session));
        live.insert(key.clone(), session.clone());
        Some(session)
    }
}

fn read_handed(file: &Path) -> io::Result<Vec<(SessionKey, Away)>> {
    match std::fs::read(file) {
        Ok(bytes) => Ok(serde_json::from_slice(&bytes)?),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(error),
    }
}

#[derive(Default)]
pub struct ChapterWords(Mutex<Option<(String, Vec<u64>)>>);

fn words_in(doc: &ReaderDoc, chapter: usize, from: usize, to: Option<usize>) -> u64 {
    let Some(text) = doc.chapter_text(chapter) else {
        return 0;
    };
    let to = to.unwrap_or(text.len()).min(text.len());
    if from >= to {
        return 0;
    }
    ryn_formats::count_words(&text.slice(from..to))
}

impl ChapterWords {
    fn of(&self, hash: &str, doc: &ReaderDoc) -> Vec<u64> {
        let mut slot = self.0.lock();
        if let Some((known, words)) = slot.as_ref()
            && known == hash
        {
            return words.clone();
        }
        let words: Vec<u64> = (0..doc.chapters().len())
            .map(|i| words_in(doc, i, 0, None))
            .collect();
        *slot = Some((hash.to_owned(), words.clone()));
        words
    }
}

fn words_between(doc: &ReaderDoc, chapter_words: &[u64], from: Place, to: Place) -> u64 {
    if to <= from {
        return 0;
    }
    if from.0 == to.0 {
        return words_in(doc, from.0, from.1 as usize, Some(to.1 as usize));
    }
    words_in(doc, from.0, from.1 as usize, None)
        + chapter_words[from.0 + 1..to.0].iter().sum::<u64>()
        + words_in(doc, to.0, 0, Some(to.1 as usize))
}

fn place_of(doc: &ReaderDoc, position: Option<&ReadingPosition>) -> Place {
    position
        .and_then(|p| doc.chapter_index(&p.chapter).map(|i| (i, p.offset)))
        .unwrap_or((0, 0))
}

fn take_record(book: BookId, session: &mut Session, now: Timestamp) -> Option<Event> {
    let seconds = (session.millis + 500) / 1000;
    let record = (session.stored && seconds > 0).then(|| Event::ReadingTimeRecorded {
        book,
        started: session.started,
        seconds: seconds as u64,
        sample_words: session.sample_words,
        sample_seconds: ((session.sample_millis + 500) / 1000) as u64,
        sample_pages: session.sample_pages,
    });
    session.started = now;
    session.millis = 0;
    session.sample_words = 0;
    session.sample_millis = 0;
    session.sample_pages = 0;
    record
}

impl dyn ReadingHost + '_ {
    fn now(&self) -> Timestamp {
        self.clock().now()
    }

    pub fn reading_speed(&self, library: &LibraryId) -> ApiResult<f64> {
        let (mut words, seconds) = self.with_store(library, |store| {
            store.cache().reading_speed().map_err(store_error)
        })?;
        // The cache keeps the sum at most 2^50 seconds: the milliseconds fit in an `i64`.
        let mut millis = seconds as i64 * 1000;
        for session in self.reading_fields().sessions.of_library(library) {
            let session = session.lock();
            if !session.comic {
                words += session.sample_words;
                millis += session.sample_millis;
            }
        }
        Ok(words_per_minute(words, (millis / 1000) as u64))
    }

    pub fn comic_speed(&self, library: &LibraryId) -> ApiResult<f64> {
        let (mut pages, seconds) = self.with_store(library, |store| {
            store.cache().comic_speed().map_err(store_error)
        })?;
        // The cache keeps the sum at most 2^50 seconds: the milliseconds fit in an `i64`.
        let mut millis = seconds as i64 * 1000;
        for session in self.reading_fields().sessions.of_library(library) {
            let session = session.lock();
            if session.comic {
                pages += session.sample_pages;
                millis += session.sample_millis;
            }
        }
        Ok(pages_per_minute(pages, (millis / 1000) as u64))
    }

    pub fn open_reader_for(
        &self,
        owner: &SessionOwner,
        library: &LibraryId,
        book: BookId,
        private: bool,
    ) -> ApiResult<ReaderBook> {
        let reader = self.open_reader_book(library, book)?;
        self.start_session(owner, library, book, reader.position.as_ref(), private)?;
        Ok(reader)
    }

    pub fn open_comic_for(
        &self,
        owner: &SessionOwner,
        library: &LibraryId,
        book: BookId,
        private: bool,
    ) -> ApiResult<ComicBook> {
        let comic = self.open_comic_book(library, book)?;
        let page = comic.page_of(comic.position.as_ref());
        self.start_comic_session(owner, library, book, page, private)?;
        Ok(comic)
    }

    pub fn close_reader_for(
        &self,
        owner: &SessionOwner,
        library: &LibraryId,
        book: BookId,
    ) -> ApiResult<()> {
        let ended = self.end_session(owner, library, book);
        self.after_close(library, book);
        ended
    }

    fn after_close(&self, library: &LibraryId, book: BookId) {
        let still_open = self
            .reading_fields()
            .sessions
            .live
            .lock()
            .keys()
            .any(|(_, open, other)| open == library && *other == book);
        if !still_open {
            self.close_reader_book(library, book);
            self.close_comic(library, book);
        }
        self.recount_kept_facts(library);
    }

    /// `gone` runs under the lock of the sessions: if the owner comes back before the check,
    /// nothing ends.
    pub fn end_sessions_of(&self, owner: &SessionOwner, gone: &dyn Fn() -> bool) {
        let finishing = self.reading_fields().sessions.finishing.read();
        let ending: Vec<(SessionKey, Arc<Mutex<Session>>)> = {
            let mut sessions = self.reading_fields().sessions.live.lock();
            if !gone() {
                return;
            }
            let keys: Vec<SessionKey> = sessions
                .keys()
                .filter(|(who, _, _)| who == owner)
                .cloned()
                .collect();
            keys.into_iter()
                .filter_map(|key| {
                    let session = sessions.remove(&key)?;
                    Some((key, session))
                })
                .collect()
        };
        #[cfg(any(test, feature = "test-support"))]
        self.reading_fields().sessions.pauses.out_of_the_list();
        for (key, session) in &ending {
            let (_, library, book) = key;
            let _ = self.finish_session(library, *book, session, Some(key));
        }
        drop(finishing);
        for ((_, library, book), _) in &ending {
            self.after_close(library, *book);
        }
    }

    pub fn end_all_sessions(&self) {
        #[cfg(any(test, feature = "test-support"))]
        self.reading_fields().sessions.pauses.release_waits();
        let all = self.reading_fields().sessions.finishing.write();
        let ending: Vec<(SessionKey, Arc<Mutex<Session>>)> =
            self.reading_fields().sessions.live.lock().drain().collect();
        drop(all);
        for (key, session) in ending {
            let (_, library, book) = &key;
            let _ = self.finish_session(library, *book, &session, Some(&key));
            self.after_close(library, *book);
        }
        self.hand_over_sessions();
    }

    /// A private reading stays out of the file: it leaves no trace on the disk.
    fn hand_over_sessions(&self) {
        let file = self.paths().sessions_to_continue_file();
        let now = self.now();
        let mut away = self.reading_fields().sessions.away.lock();
        let goes = |a: &Away| !a.private && now.0 - a.at.0 < AWAY_LIFETIME_MS;
        if !away.values().any(goes) {
            return;
        }
        let written = read_handed(&file).and_then(|waiting| {
            let mut all: HashMap<SessionKey, Away> = waiting.into_iter().collect();
            all.extend(away.iter().map(|(key, a)| (key.clone(), *a)));
            all.retain(|_, a| goes(a));
            let all: Vec<(SessionKey, Away)> = all.into_iter().collect();
            ryn_api::fs_temp::replace(&file, &serde_json::to_vec(&all)?)
        });
        match written {
            Ok(()) => away.retain(|_, a| a.private),
            Err(error) => log::warn!("the open readings do not move: {error}"),
        }
    }

    /// If the file cannot be removed, no session goes on: a session that two processes take would
    /// count a time twice.
    pub fn continue_handed_sessions(&self) {
        let file = self.paths().sessions_to_continue_file();
        let taken = read_handed(&file).and_then(|handed| {
            if !handed.is_empty() {
                ryn_api::fs_retry::remove_file(&file)?;
            }
            Ok(handed)
        });
        match taken {
            Ok(handed) => self.reading_fields().sessions.away.lock().extend(handed),
            Err(error) => log::warn!("the open readings do not go on: {error}"),
        }
    }

    pub fn set_reading_position_for(
        &self,
        owner: &SessionOwner,
        library: &LibraryId,
        book: BookId,
        position: &ReadingPosition,
    ) -> ApiResult<()> {
        self.set_reading_position_at(owner, library, book, position, None)
    }

    pub fn set_reading_position_at(
        &self,
        owner: &SessionOwner,
        library: &LibraryId,
        book: BookId,
        position: &ReadingPosition,
        changed: Option<Timestamp>,
    ) -> ApiResult<()> {
        // It is refused before a page turn ends an interval of the session.
        crate::reader::check_position(position)?;
        let (share, taken) = match self.share_read(library, book, position) {
            Ok(share) => (share, self.turn_page(owner, library, book, position)?),
            // A page turn that waited holds back each change after it until it is stored.
            Err(error) if changed.is_some() && crate::reader::book_does_not_open(&error) => {
                ((None, false), None)
            }
            Err(error) => return Err(error),
        };
        let (percent, starts_read) = share;
        let time_read = taken.as_ref().map(|(record, _)| record.clone());
        #[cfg(any(test, feature = "test-support"))]
        self.reading_fields().sessions.pauses.page_turn_writes();
        let unsaved = self.reading_fields().sessions.take_unsaved(library, book);
        let written = self.with_store(library, |store| {
            self.detail(store, book)?;
            let now = store.now();
            if let Some(changed) = changed
                && ryn_host::reading::has_newer_place(store, book, changed)?
            {
                let mut events: Vec<Event> = unsaved.clone();
                events.extend(time_read.clone());
                return append(store, events);
            }
            // The place and its progress have one time: a progress of the reader is never later
            // than its own place.
            let at = changed.map_or(now, |changed| changed.min(now));
            let mut events = crate::reader::position_events(store, book, position, at)?;
            let place_moves = !events.is_empty();
            events.extend(unsaved.iter().cloned());
            events.extend(time_read.clone());
            if let Some(percent) = percent {
                let state = reading_state(store, book)?;
                // The last-read date is the time of the progress, so a page turn inside the same
                // percent moves it too.
                events.extend(ryn_host::reading::progress_events(
                    book,
                    &state,
                    percent,
                    at,
                    place_moves,
                )?);
                if starts_read
                    && matches!(
                        state.status,
                        None | Some(ReadingStatus::ToRead) | Some(ReadingStatus::NextUp)
                    )
                {
                    events.extend(ryn_host::reading::status_events(
                        book,
                        &state,
                        Some(ReadingStatus::CurrentlyReading),
                        at,
                    ));
                }
            }
            append(store, events)
        });
        if written.is_err() {
            let sessions = &self.reading_fields().sessions;
            sessions.keep_unsaved(library, book, unsaved);
            if let Some((record, session)) = taken {
                sessions.give_back(library, book, record, &session);
            }
        }
        written
    }

    /// The percent, and if the place starts a read: the first 1 % of a long book is 0 %, and it
    /// starts a read too.
    fn share_read(
        &self,
        library: &LibraryId,
        book: BookId,
        position: &ReadingPosition,
    ) -> ApiResult<(Option<f32>, bool)> {
        if let Some(pages) = self.comic_pages(library, book)? {
            let index = crate::comics::page_index(position);
            return Ok((ryn_api::comic_percent(index, pages), index > 0));
        }
        let percent = self.reading_percent(library, book, position)?;
        Ok((percent, percent.is_some()))
    }

    fn start_comic_session(
        &self,
        owner: &SessionOwner,
        library: &LibraryId,
        book: BookId,
        page: usize,
        private: bool,
    ) -> ApiResult<()> {
        self.end_session(owner, library, book)?;
        let mut session = Session::new(self.now(), (page, 0), true);
        session.private = private;
        self.reading_fields().sessions.live.lock().insert(
            (owner.clone(), library.clone(), book),
            Arc::new(Mutex::new(session)),
        );
        Ok(())
    }

    fn start_session(
        &self,
        owner: &SessionOwner,
        library: &LibraryId,
        book: BookId,
        position: Option<&ReadingPosition>,
        private: bool,
    ) -> ApiResult<()> {
        let (doc, _) = self.open_doc(library, book)?;
        let place = place_of(&doc.lock(), position);
        self.end_session(owner, library, book)?;
        let mut session = Session::new(self.now(), place, false);
        session.private = private;
        self.reading_fields().sessions.live.lock().insert(
            (owner.clone(), library.clone(), book),
            Arc::new(Mutex::new(session)),
        );
        Ok(())
    }

    /// The open of the book comes before the lock of the session: a close does not wait for the
    /// store or the parse of a page turn.
    fn turn_page(
        &self,
        owner: &SessionOwner,
        library: &LibraryId,
        book: BookId,
        position: &ReadingPosition,
    ) -> ApiResult<Option<(Event, Arc<Mutex<Session>>)>> {
        let Some(shared) = self
            .reading_fields()
            .sessions
            .get_or_resume(&(owner.clone(), library.clone(), book), &|| self.now())
        else {
            return Ok(None);
        };
        let comic = shared.lock().comic;
        let opened = if comic {
            None
        } else {
            Some(self.open_doc(library, book).map(|(doc, hash)| {
                let (words, place) = {
                    let read = doc.lock();
                    (
                        self.reading_fields().chapter_words.of(&hash, &read),
                        place_of(&read, Some(position)),
                    )
                };
                (doc, words, place)
            }))
        };
        let mut session = shared.lock();
        if session.ended {
            return Ok(None);
        }
        let Some(opened) = opened else {
            let record = self.turn_comic_page(book, &mut session, position);
            return Ok(record.map(|record| (record, shared.clone())));
        };
        let (doc, chapter_words, place) = opened?;
        let doc = doc.lock();
        let now = self.now();
        let millis = now.0 - session.last.0;
        // An interval over the idle limit ends the record, so a record holds no gap.
        let mut before_gap = None;
        if (0..=IDLE_LIMIT_SECONDS * 1000).contains(&millis) {
            session.millis += millis;
            let words = words_between(&doc, &chapter_words, session.place, place);
            let minutes = millis as f64 / 60_000.0;
            if words > 0 && minutes > 0.0 && SAMPLE_RANGE.contains(&(words as f64 / minutes)) {
                session.sample_words += words;
                session.sample_millis += millis;
            }
        } else {
            before_gap = take_record(book, &mut session, now);
        }
        session.last = now;
        session.place = place;
        session.stored = true;
        let record = if session.millis >= WRITE_EVERY_SECONDS * 1000 {
            take_record(book, &mut session, now)
        } else {
            before_gap
        };
        Ok(record.map(|record| (record, shared.clone())))
    }

    fn turn_comic_page(
        &self,
        book: BookId,
        session: &mut Session,
        position: &ReadingPosition,
    ) -> Option<Event> {
        let page = crate::comics::page_index(position);
        let now = self.now();
        let millis = now.0 - session.last.0;
        let mut before_gap = None;
        if (0..=IDLE_LIMIT_SECONDS * 1000).contains(&millis) {
            session.millis += millis;
            let pages = page.saturating_sub(session.place.0) as u64;
            let minutes = millis as f64 / 60_000.0;
            if pages > 0 && minutes > 0.0 && COMIC_SAMPLE_RANGE.contains(&(pages as f64 / minutes))
            {
                session.sample_pages += pages;
                session.sample_millis += millis;
            }
        } else {
            before_gap = take_record(book, session, now);
        }
        session.last = now;
        session.place = (page, 0);
        session.stored = true;
        if session.millis >= WRITE_EVERY_SECONDS * 1000 {
            take_record(book, session, now)
        } else {
            before_gap
        }
    }

    fn end_session(
        &self,
        owner: &SessionOwner,
        library: &LibraryId,
        book: BookId,
    ) -> ApiResult<()> {
        let key = (owner.clone(), library.clone(), book);
        self.reading_fields().sessions.away.lock().remove(&key);
        let _finishing = self.reading_fields().sessions.finishing.read();
        let Some(shared) = self.reading_fields().sessions.live.lock().remove(&key) else {
            return Ok(());
        };
        self.finish_session(library, book, &shared, None)
    }

    fn finish_session(
        &self,
        library: &LibraryId,
        book: BookId,
        shared: &Mutex<Session>,
        away: Option<&SessionKey>,
    ) -> ApiResult<()> {
        let record = {
            let mut session = shared.lock();
            session.ended = true;
            let now = self.now();
            let millis = now.0 - session.last.0;
            let counted = if (0..=IDLE_LIMIT_SECONDS * 1000).contains(&millis) {
                session.millis += millis;
                now
            } else {
                session.last
            };
            // Without a stored position, `take_record` writes no time: the session goes on from the
            // open of the book.
            let counted = if session.stored {
                counted
            } else {
                session.last
            };
            if let Some(key) = away {
                let mut sessions = self.reading_fields().sessions.away.lock();
                sessions.retain(|_, a| now.0 - a.at.0 < AWAY_LIFETIME_MS);
                sessions.insert(
                    key.clone(),
                    Away {
                        place: session.place,
                        stored: session.stored,
                        private: session.private && !session.stored,
                        comic: session.comic,
                        at: counted,
                    },
                );
            }
            take_record(book, &mut session, now)
        };
        let mut records = self.reading_fields().sessions.take_unsaved(library, book);
        records.extend(record);
        if records.is_empty() {
            return Ok(());
        }
        let written = self.with_store(library, |store| append(store, records.clone()));
        if written.is_err() {
            self.reading_fields()
                .sessions
                .keep_unsaved(library, book, records);
        }
        written
    }

    pub fn time_left(
        &self,
        library: &LibraryId,
        book: BookId,
        position: &ReadingPosition,
    ) -> ApiResult<TimeLeft> {
        let wpm = self.reading_speed(library)?;
        if let Some(pages) = self.comic_pages(library, book)? {
            // The last page reads as 100 % (`ryn_api::comic_percent`): nothing is left there.
            let ppm = self.comic_speed(library)?;
            let index = crate::comics::page_index(position);
            let rest = if index + 1 >= pages { 0 } else { pages - index };
            return Ok(TimeLeft {
                chapter_seconds: None,
                book_seconds: Some((rest as f64 * 60.0 / ppm).ceil() as u64),
                words_per_minute: wpm.round() as u32,
            });
        }
        let (doc, hash) = self.open_doc(library, book)?;
        let doc = doc.lock();
        let chapter_words = self.reading_fields().chapter_words.of(&hash, &doc);
        let here = place_of(&doc, Some(position));
        let end_of_book = (chapter_words.len().saturating_sub(1), u32::MAX);
        let chapter_end = if doc.toc().is_empty() {
            (here.0, u32::MAX)
        } else {
            doc.toc()
                .iter()
                .map(|e| (e.chapter as usize, e.offset))
                .filter(|p| *p > here)
                .min()
                .unwrap_or(end_of_book)
        };
        let chapter = words_between(&doc, &chapter_words, here, chapter_end);
        let rest = words_between(&doc, &chapter_words, here, end_of_book);
        Ok(TimeLeft {
            chapter_seconds: Some(seconds_for(chapter, wpm)),
            book_seconds: Some(seconds_for(rest, wpm)),
            words_per_minute: wpm.round() as u32,
        })
    }
}

#[cfg(any(test, feature = "test-support"))]
#[derive(Default)]
pub struct SessionPauses {
    pub out_of_the_list: Mutex<Option<Box<dyn Fn() + Send + Sync>>>,
    pub release_waits: Mutex<Option<Box<dyn Fn() + Send + Sync>>>,
    pub page_turn_writes: Mutex<Option<Box<dyn Fn() + Send + Sync>>>,
}

#[cfg(any(test, feature = "test-support"))]
impl SessionPauses {
    pub(crate) fn out_of_the_list(&self) {
        if let Some(pause) = &*self.out_of_the_list.lock() {
            pause();
        }
    }

    pub(crate) fn release_waits(&self) {
        if let Some(pause) = &*self.release_waits.lock() {
            pause();
        }
    }

    pub(crate) fn page_turn_writes(&self) {
        if let Some(pause) = &*self.page_turn_writes.lock() {
            pause();
        }
    }
}

#[cfg(any(test, feature = "test-support"))]
pub mod doors {
    use std::collections::HashMap;
    use std::sync::Arc;

    use parking_lot::Mutex;
    use ryn_api::{ApiResult, BookId, LibraryId, ReadingPosition};
    use ryn_reader::ReaderDoc;
    use ryn_store::Event;

    use super::{Away, ChapterWords, Session, SessionKey, SessionOwner, Sessions};
    use crate::{ReadingFields, ReadingHost};

    pub fn sessions(fields: &ReadingFields) -> &Sessions {
        &fields.sessions
    }

    pub fn chapter_words(fields: &ReadingFields) -> &ChapterWords {
        &fields.chapter_words
    }

    pub fn live(sessions: &Sessions) -> &Mutex<HashMap<SessionKey, Arc<Mutex<Session>>>> {
        &sessions.live
    }

    pub fn away(sessions: &Sessions) -> &Mutex<HashMap<SessionKey, Away>> {
        &sessions.away
    }

    pub fn unsaved(sessions: &Sessions) -> &Mutex<HashMap<(LibraryId, BookId), Vec<Event>>> {
        &sessions.unsaved
    }

    pub fn chapter_words_of(words: &ChapterWords, hash: &str, doc: &ReaderDoc) -> Vec<u64> {
        words.of(hash, doc)
    }

    pub fn words_between(
        doc: &ReaderDoc,
        chapter_words: &[u64],
        from: (usize, u32),
        to: (usize, u32),
    ) -> u64 {
        super::words_between(doc, chapter_words, from, to)
    }

    pub fn place_of(doc: &ReaderDoc, position: Option<&ReadingPosition>) -> (usize, u32) {
        super::place_of(doc, position)
    }

    pub fn turn_page(
        host: &dyn ReadingHost,
        owner: &SessionOwner,
        library: &LibraryId,
        book: BookId,
        position: &ReadingPosition,
    ) -> ApiResult<Option<Event>> {
        let taken = host.turn_page(owner, library, book, position)?;
        Ok(taken.map(|(record, _)| record))
    }

    pub fn end_session(
        host: &dyn ReadingHost,
        owner: &SessionOwner,
        library: &LibraryId,
        book: BookId,
    ) -> ApiResult<()> {
        host.end_session(owner, library, book)
    }
}

#[cfg(test)]
#[path = "reading_time_sessions_and_samples_tests.rs"]
mod reading_time_sessions_and_samples_tests;
