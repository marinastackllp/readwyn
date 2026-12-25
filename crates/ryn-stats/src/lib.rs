//! The reading stats and the year in review: the figures of a range and the cards of a year,
//! counted from the sessions that `ryn-reading` records and `ryn-store` keeps.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

pub mod figures;
pub mod review;

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use parking_lot::Mutex;
use ryn_api::{
    ApiResult, BookId, Day, FINISHED_SHOWN, FinishedBook, Genre, LibraryId, LibraryInfo,
    ReadingStats, ReviewBook, ReviewTeaser, StatsQuery, StatsScope, YearReview,
};
use ryn_covers as covers;
use ryn_host::Host;
use ryn_host::config;
use ryn_host::store::{lock_store, store_error};
use ryn_host::zone;
use ryn_store::{SmartSql, Store, StoredWord};

use figures::{FactBook, FactHighlight, FactRead, FactSession, FactWord, Facts, Figures};
use zone::Zone;

#[derive(Default)]
pub struct StatsFields {
    pub(crate) known_facts: Arc<KnownFacts>,
    pub(crate) known_genres: KnownGenres,
    pub(crate) known_labels: KnownLabels,
}

pub trait StatsHost: Host {
    fn stats_fields(&self) -> &StatsFields;
    fn known_thumbs(&self) -> &covers::KnownThumbs;
    fn libraries(&self) -> ApiResult<Vec<LibraryInfo>>;
    fn chosen_smart_sql(
        &self,
        library: &LibraryId,
        filter: &ryn_api::Filter,
    ) -> ApiResult<Option<SmartSql>>;
    fn stored_words(&self, of: Option<&LibraryId>) -> ApiResult<Vec<StoredWord>>;
}

/// After the close of a reader, the window lists the library, and the count holds the store: the
/// list must not wait for it.
const RECOUNT_AFTER: std::time::Duration = std::time::Duration::from_millis(500);

type Joined = (Vec<Arc<Facts>>, Arc<Facts>);

type Versioned<T> = (u64, Arc<T>);

/// The highlights are apart: only year in review reads them, and their text is the largest part of
/// the reading data.
#[derive(Default)]
pub(crate) struct KnownFacts {
    libraries: Mutex<HashMap<LibraryId, Versioned<Facts>>>,
    highlights: Mutex<HashMap<LibraryId, Versioned<Vec<ryn_store::StatsHighlight>>>>,
    all: Mutex<Option<Joined>>,
}

impl dyn StatsHost + '_ {
    pub(crate) fn with_store<T>(
        &self,
        library: &LibraryId,
        f: impl FnOnce(&mut ryn_store::Store) -> ApiResult<T>,
    ) -> ApiResult<T> {
        ryn_host::with_store(self, library, f)
    }

    fn library_facts(&self, library: &LibraryId) -> ApiResult<Arc<Facts>> {
        self.with_store(library, |store| {
            count_facts(store, library, &self.stats_fields().known_facts)
        })
    }

    /// The close of a reader calls it, so that the next visit of Stats does not read the store.
    pub fn recount_kept_facts(&self, library: &LibraryId) {
        let kept = self
            .stats_fields()
            .known_facts
            .libraries
            .lock()
            .contains_key(library);
        if !kept {
            return;
        }
        let Ok(store) = self.store(library) else {
            return;
        };
        let (store, known, library) = (
            Arc::downgrade(&store),
            self.stats_fields().known_facts.clone(),
            library.clone(),
        );
        let recount = move || {
            std::thread::sleep(RECOUNT_AFTER);
            let Some(store) = store.upgrade() else {
                return;
            };
            if let Ok(store) = crate::lock_store(&store) {
                let _ = count_facts(&store, &library, &known);
            }
        };
        // Without a thread, the next visit of Stats counts.
        let _ = std::thread::Builder::new()
            // Not UI text: the name of a thread.
            .name("readwyn-recount".to_owned())
            .spawn(recount);
    }

    fn scope_libraries(&self, scope: &StatsScope) -> ApiResult<Vec<LibraryId>> {
        Ok(match scope {
            StatsScope::Library(id) => vec![id.clone()],
            StatsScope::All => self.libraries()?.into_iter().map(|l| l.id).collect(),
        })
    }

    fn scope_facts(&self, scope: &StatsScope) -> ApiResult<Arc<Facts>> {
        let libraries = self.scope_libraries(scope)?;
        let parts: Vec<Arc<Facts>> = libraries
            .iter()
            .map(|l| self.library_facts(l))
            .collect::<ApiResult<_>>()?;
        if let [one] = parts.as_slice() {
            return Ok(one.clone());
        }
        let mut all = self.stats_fields().known_facts.all.lock();
        if let Some((joined, facts)) = all.as_ref()
            && joined.len() == parts.len()
            && joined.iter().zip(&parts).all(|(a, b)| Arc::ptr_eq(a, b))
        {
            return Ok(facts.clone());
        }
        let facts = Arc::new(Facts::join(
            &parts.iter().map(|p| p.as_ref()).collect::<Vec<_>>(),
        ));
        *all = Some((parts, facts.clone()));
        Ok(facts)
    }

    fn scope_highlights(&self, scope: &StatsScope, facts: &Facts) -> ApiResult<Vec<FactHighlight>> {
        let index: HashMap<(&LibraryId, BookId), usize> = facts
            .books
            .iter()
            .enumerate()
            .map(|(i, b)| ((&b.library, b.id), i))
            .collect();
        let mut out = Vec::new();
        for library in self.scope_libraries(scope)? {
            let rows = self.with_store(&library, |store| {
                let version = store.version();
                if let Some((v, rows)) = self
                    .stats_fields()
                    .known_facts
                    .highlights
                    .lock()
                    .get(&library)
                    && *v == version
                {
                    return Ok(rows.clone());
                }
                let rows = Arc::new(store.cache().stats_highlights().map_err(store_error)?);
                self.stats_fields()
                    .known_facts
                    .highlights
                    .lock()
                    .insert(library.clone(), (version, rows.clone()));
                Ok(rows)
            })?;
            out.extend(rows.iter().filter_map(|h| {
                Some(FactHighlight {
                    book: *index.get(&(&library, h.book))?,
                    created: h.created,
                    text: h.text.clone(),
                })
            }));
        }
        out.sort_by_key(|h| h.created);
        Ok(out)
    }

    fn scope_words(&self, scope: &StatsScope, facts: &Facts) -> ApiResult<Vec<FactWord>> {
        let titles: HashMap<(&LibraryId, BookId), &str> = facts
            .books
            .iter()
            .map(|b| ((&b.library, b.id), b.title.as_str()))
            .collect();
        let mut terms = Vec::new();
        let library = match scope {
            StatsScope::All => None,
            StatsScope::Library(id) => Some(id),
        };
        for word in self.stored_words(library)? {
            let in_scope = match (scope, &word.library) {
                (StatsScope::All, _) => true,
                (StatsScope::Library(id), Some(l)) => l == id,
                (StatsScope::Library(_), None) => false,
            };
            if !in_scope {
                continue;
            }
            let mut book_title = word
                .library
                .as_ref()
                .zip(word.book)
                .and_then(|(l, b)| titles.get(&(l, b)).map(|t| t.to_string()));
            if book_title.is_none()
                && let (Some(l), Some(b)) = (&word.library, word.book)
            {
                book_title = self
                    .with_store(l, |store| {
                        Ok(store.cache().book_row(b, store.blobs()).ok().flatten())
                    })
                    .ok()
                    .flatten()
                    .map(|r| r.title);
            }
            terms.push(FactWord {
                term: word.term,
                saved_at: word.saved_at,
                book_title,
            });
        }
        Ok(terms)
    }

    fn today(&self, zone: &dyn Zone) -> Day {
        zone::day_of(zone, self.clock().now())
    }

    fn fact_rows(
        &self,
        facts: &Facts,
        books: &[usize],
    ) -> ApiResult<HashMap<usize, ryn_api::BookRow>> {
        let mut by_library: HashMap<&LibraryId, Vec<usize>> = HashMap::new();
        for &i in books {
            by_library
                .entry(&facts.books[i].library)
                .or_default()
                .push(i);
        }
        let mut out = HashMap::new();
        for (library, list) in by_library {
            let ids: Vec<BookId> = list.iter().map(|&i| facts.books[i].id).collect();
            let mut rows = self.with_store(library, |store| {
                store
                    .cache()
                    .book_rows(&ids, store.blobs())
                    .map_err(store_error)
            })?;
            covers::add_thumbnails(
                &self.paths().cover_thumbs(library, covers::GRID),
                &mut rows,
                self.known_thumbs(),
            );
            for row in rows {
                if let Some(&i) = list.iter().find(|&&i| facts.books[i].id == row.id) {
                    out.insert(i, row);
                }
            }
        }
        Ok(out)
    }

    pub fn reading_stats_of(&self, query: &StatsQuery) -> ApiResult<ReadingStats> {
        let zone = zone::zone(query.zone.as_deref());
        let facts = self.scope_facts(&query.scope)?;
        let today = self.today(zone.as_ref());
        let f = figures::figures(
            zone.as_ref(),
            &facts,
            query.range,
            query.day.unwrap_or(today),
            today,
        );
        let shown: Vec<usize> = f
            .finished
            .iter()
            .take(FINISHED_SHOWN)
            .map(|fin| fin.book)
            .collect();
        let rows = self.fact_rows(&facts, &shown)?;
        let mut stats = stats_of(f, &facts, &rows);
        if let (StatsScope::All, Some(library)) = (&query.scope, &query.years_of) {
            let theirs = self.library_facts(library)?;
            let days = figures::daily(zone.as_ref(), &theirs);
            stats.review_years = figures::review_years(zone.as_ref(), &theirs, &days, today);
        }
        Ok(stats)
    }

    fn review_covers(
        &self,
        facts: &Facts,
        books: &mut dyn Iterator<Item = &ReviewBook>,
    ) -> ApiResult<HashMap<(LibraryId, BookId), Option<std::path::PathBuf>>> {
        let mut wanted = Vec::new();
        for b in books {
            if let Some(i) = facts
                .books
                .iter()
                .position(|x| x.library == b.library && x.id == b.book)
            {
                wanted.push(i);
            }
        }
        wanted.sort_unstable();
        wanted.dedup();
        let rows = self.fact_rows(facts, &wanted)?;
        Ok(rows
            .into_iter()
            .map(|(i, row)| {
                let cover = row.thumb_path;
                ((facts.books[i].library.clone(), facts.books[i].id), cover)
            })
            .collect())
    }

    pub fn year_review_of(&self, query: &StatsQuery, year: i32) -> ApiResult<YearReview> {
        let zone = zone::zone(query.zone.as_deref());
        let facts = self.scope_facts(&query.scope)?;
        let highlights = self.scope_highlights(&query.scope, &facts)?;
        let words = self.scope_words(&query.scope, &facts)?;
        let today = self.today(zone.as_ref());
        let book = |i: usize, finished: Option<Day>| card_book(&facts, i, finished);
        let Some(mut review) = review::review(
            zone.as_ref(),
            &facts,
            &highlights,
            &words,
            year,
            today,
            &book,
        ) else {
            return Ok(YearReview {
                year: year.clamp(figures::FIRST_YEAR, figures::LAST_YEAR),
                shelf: Vec::new(),
                authors: None,
                cards: Vec::new(),
            });
        };
        let mut books = Vec::new();
        ryn_api::stats::each_review_book(&review, &mut |b| books.push(b.clone()));
        let covers = self.review_covers(&facts, &mut books.iter())?;
        ryn_api::stats::each_review_book_mut(&mut review, &mut |b| {
            b.cover = covers.get(&(b.library.clone(), b.book)).cloned().flatten();
        });
        Ok(review)
    }

    pub fn review_season(&self, library: &LibraryId) -> ApiResult<Option<(i32, bool)>> {
        let zone = zone::zone(None);
        let Some(year) = review::season(self.today(zone.as_ref())) else {
            return Ok(None);
        };
        let stored = crate::config::Settings::load(self.paths());
        let closed = stored
            .year_review_closed_by_library
            .get(library)
            .is_some_and(|years| years.contains(&year));
        Ok(Some((year, closed)))
    }

    pub fn year_review_card_of(&self, library: &LibraryId) -> ApiResult<Option<ReviewTeaser>> {
        let Some((year, closed)) = self.review_season(library)? else {
            return Ok(None);
        };
        let zone = zone::zone(None);
        let facts = self.scope_facts(&StatsScope::Library(library.clone()))?;
        let today = self.today(zone.as_ref());
        // The card takes the figures of the summary card of the story, so the two never disagree.
        // The highlights and the words give no figure of the summary.
        let book = |i: usize, finished: Option<Day>| card_book(&facts, i, finished);
        let Some(story) = review::review(zone.as_ref(), &facts, &[], &[], year, today, &book)
        else {
            return Ok(None);
        };
        let Some(mut teaser) = ryn_api::stats::teaser_of(&story, closed) else {
            return Ok(None);
        };
        let pictures = self.review_covers(&facts, &mut teaser.covers.iter())?;
        for b in &mut teaser.covers {
            b.cover = pictures
                .get(&(b.library.clone(), b.book))
                .cloned()
                .flatten();
        }
        Ok(Some(teaser))
    }

    pub fn close_year_review_card_of(&self, library: &LibraryId, year: i32) -> ApiResult<()> {
        crate::config::Settings::update(self.paths(), |stored| {
            let years = stored
                .year_review_closed_by_library
                .entry(library.clone())
                .or_default();
            if !years.contains(&year) {
                years.push(year);
                years.sort_unstable();
            }
            Ok(())
        })
    }
}

fn count_facts(
    store: &ryn_store::Store,
    library: &LibraryId,
    known: &KnownFacts,
) -> ApiResult<Arc<Facts>> {
    let version = store.version();
    if let Some((v, facts)) = known.libraries.lock().get(library)
        && *v == version
    {
        return Ok(facts.clone());
    }
    let cache = store.cache();
    let books = cache.stats_books().map_err(store_error)?;
    let index: HashMap<BookId, usize> = books.iter().enumerate().map(|(i, b)| (b.id, i)).collect();
    let mut classify = ryn_library3d::genre::Classifier::new();
    let books = books
        .into_iter()
        .map(|b| {
            let genre = classify.primary(b.section_chosen, &b.genres, &b.tags);
            FactBook {
                library: library.clone(),
                id: b.id,
                title: b.title,
                authors: b.authors,
                series: b.series,
                genre: (genre != Genre::Other).then_some(genre),
                pages: b.page_count.filter(|p| *p > 0),
                words: b.word_count,
                comic: b.comic,
                time_spent: b.time_spent,
            }
        })
        .collect();
    let sessions = cache
        .stats_sessions()
        .map_err(store_error)?
        .into_iter()
        .filter_map(|s| {
            Some(FactSession {
                book: *index.get(&s.book)?,
                started: s.started,
                seconds: s.seconds,
                sample_words: s.sample_words,
                sample_seconds: s.sample_seconds,
                sample_pages: s.sample_pages,
            })
        })
        .collect();
    let reads = cache
        .stats_reads()
        .map_err(store_error)?
        .into_iter()
        .filter_map(|r| {
            Some(FactRead {
                book: *index.get(&r.book)?,
                started: r.started,
                finished: r.finished,
                rating: r.rating,
            })
        })
        .collect();
    let facts = Arc::new(Facts {
        books,
        sessions,
        reads,
    });
    known
        .libraries
        .lock()
        .insert(library.clone(), (version, facts.clone()));
    Ok(facts)
}

fn card_book(facts: &Facts, i: usize, finished: Option<Day>) -> ReviewBook {
    let b = &facts.books[i];
    ReviewBook {
        library: b.library.clone(),
        book: b.id,
        title: b.title.clone(),
        authors: b.authors.clone(),
        cover: None,
        finished,
    }
}

fn stats_of(f: Figures, facts: &Facts, rows: &HashMap<usize, ryn_api::BookRow>) -> ReadingStats {
    let finished = f
        .finished
        .iter()
        .take(FINISHED_SHOWN)
        .filter_map(|fin| {
            Some(FinishedBook {
                library: facts.books[fin.book].library.clone(),
                row: rows.get(&fin.book)?.clone(),
                finished: fin.day,
                rating: fin.rating,
                pages: facts.books[fin.book].pages,
            })
        })
        .collect();
    ReadingStats {
        range: f.range,
        first: f.first,
        last: f.last,
        previous: f.previous,
        next: f.next,
        today: f.today,
        elapsed_days: f.elapsed_days,
        seconds: f.seconds,
        undated_seconds: f.undated_seconds,
        bars: f.bars,
        finished,
        finished_count: f.finished.len() as u32,
        finished_libraries: figures::finished_libraries(facts, &f.finished),
        finished_before: f.finished_before,
        pages: f.pages,
        paged_books: f.paged_books,
        words: f.words,
        counted_books: f.counted_books,
        current_streak: f.current_streak,
        longest_streak: f.longest_streak,
        words_per_minute: f.words_per_minute,
        by_hour: f.by_hour,
        by_weekday: f.by_weekday,
        total_seconds: f.total_seconds,
        average_seconds: f.average_seconds,
        busiest_hour: f.busiest_hour,
        busiest_weekday: f.busiest_weekday,
        authors: f.authors,
        genres: f.genres,
        series: f.series,
        average_rating: f.average_rating,
        rated_books: f.rated_books,
        review_years: f.review_years,
    }
}

/// The version is the version of the labels: a book that the reader reads keeps its genre.
#[derive(Default)]
pub(crate) struct KnownGenres(Mutex<HashMap<LibraryId, Versioned<HashMap<BookId, Genre>>>>);

#[derive(Debug, Default)]
pub struct LibraryLabels {
    pub genres: Vec<ryn_api::FacetValue>,
    pub tags: Vec<ryn_api::FacetValue>,
}

#[derive(Default)]
pub(crate) struct KnownLabels(Mutex<HashMap<LibraryId, Versioned<LibraryLabels>>>);

fn genre_counts(
    genres: &HashMap<BookId, Genre>,
    books: impl Iterator<Item = BookId>,
) -> Vec<ryn_api::FacetValue> {
    let mut counts: BTreeMap<&str, u32> = BTreeMap::new();
    for book in books {
        if let Some(genre) = genres.get(&book) {
            *counts.entry(genre.id()).or_default() += 1;
        }
    }
    counts
        .into_iter()
        .map(|(value, count)| ryn_api::FacetValue {
            value: value.to_owned(),
            count,
        })
        .collect()
}

impl dyn StatsHost + '_ {
    pub fn book_genres(&self, library: &LibraryId) -> ApiResult<Arc<HashMap<BookId, Genre>>> {
        self.with_store(library, |store| self.genres_in(library, store))
    }

    fn genres_in(
        &self,
        library: &LibraryId,
        store: &Store,
    ) -> ApiResult<Arc<HashMap<BookId, Genre>>> {
        let version = store.labels_version();
        if let Some((v, genres)) = self.stats_fields().known_genres.0.lock().get(library)
            && *v == version
        {
            return Ok(genres.clone());
        }
        let rows = store.cache().genre_rows().map_err(store_error)?;
        let mut classify = ryn_library3d::genre::Classifier::new();
        let genres: HashMap<BookId, Genre> = rows
            .iter()
            .map(|r| (r.id, classify.primary(r.section_chosen, &r.genres, &r.tags)))
            .collect();
        let genres = Arc::new(genres);
        self.stats_fields()
            .known_genres
            .0
            .lock()
            .insert(library.clone(), (version, genres.clone()));
        Ok(genres)
    }

    pub fn books_of_chosen_genre(
        &self,
        library: &LibraryId,
        filter: &ryn_api::Filter,
    ) -> ApiResult<Option<Vec<BookId>>> {
        let Some(chosen) = &filter.genre else {
            return Ok(None);
        };
        let genres = self.book_genres(library)?;
        Ok(Some(
            genres
                .iter()
                .filter(|(_, genre)| genre.id() == chosen)
                .map(|(book, _)| *book)
                .collect(),
        ))
    }

    pub fn library_labels(&self, library: &LibraryId) -> ApiResult<Arc<LibraryLabels>> {
        self.with_store(library, |store| {
            let version = store.labels_version();
            if let Some((v, labels)) = self.stats_fields().known_labels.0.lock().get(library)
                && *v == version
            {
                return Ok(labels.clone());
            }
            let genres = self.genres_in(library, store)?;
            let cache = store.cache();
            let books = cache
                .book_ids(&ryn_api::Filter::default())
                .map_err(store_error)?;
            let labels = Arc::new(LibraryLabels {
                genres: genre_counts(&genres, books.into_iter()),
                tags: cache.tag_facets().map_err(store_error)?,
            });
            self.stats_fields()
                .known_labels
                .0
                .lock()
                .insert(library.clone(), (version, labels.clone()));
            Ok(labels)
        })
    }

    pub fn genre_facets_for(
        &self,
        library: &LibraryId,
        filter: &ryn_api::Filter,
    ) -> ApiResult<Vec<ryn_api::FacetValue>> {
        let scope = ryn_store::BookScope::new(None, self.chosen_smart_sql(library, filter)?);
        self.with_store(library, |store| {
            let genres = self.genres_in(library, store)?;
            let books = store
                .cache()
                .book_ids_scoped(filter, &scope)
                .map_err(store_error)?;
            Ok(genre_counts(&genres, books.into_iter()))
        })
    }
}

#[cfg(any(test, feature = "test-support"))]
pub mod doors {
    use std::collections::HashMap;
    use std::sync::Arc;

    use parking_lot::Mutex;
    use ryn_api::LibraryId;

    use super::StatsFields;
    use super::figures::Facts;

    pub fn libraries(fields: &StatsFields) -> &Mutex<HashMap<LibraryId, (u64, Arc<Facts>)>> {
        &fields.known_facts.libraries
    }
}

#[cfg(test)]
#[path = "lib_support_tests.rs"]
mod support;

#[cfg(test)]
#[path = "lib_pages_tests.rs"]
mod pages;

#[cfg(test)]
#[path = "lib_labels_tests.rs"]
mod labels_tests;
