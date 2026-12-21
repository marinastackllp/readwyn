//! The cards of year in review. They use the figures of the year (`figures::figures`), so
//! the books, the pages, and the dates of year in review and reading stats agree. The time
//! of the story is an estimate: the time that an average reader takes for the books
//! finished in the year (`figures::Estimate`), so it differs from the time read of
//! Stats, which keeps the time read in the reader. A card without data is left out.

use std::collections::HashMap;

use ryn_api::{Day, ReviewAuthors, ReviewBook, ReviewCard, ShelfMonth, StatsRange, YearReview};

use super::figures::{FactHighlight, Facts, Figures, Finish, day_count, estimate, figures};
use super::zone::{Zone, day_of};

/// The longest quote of the highlight card, in characters.
const QUOTE_MAX: usize = 280;
/// A quote of this length or more reads well on the card, if one exists.
const QUOTE_MIN: usize = 40;
/// The card "When you read" shows if the year has at least this much time read in the
/// reader of Readwyn, with its hours: the estimate of the story has no hours. Reason: a year
/// with 5 minutes in the reader gives no busiest month and no favourite hour that mean
/// something.
pub(crate) const WHEN_MIN_SECONDS: u64 = 3600;

/// The year of the card of the library on `today`: from 1 December to 7 January. In
/// December, the year that is going on; from 1 to 7 January, the year that just ended.
/// `today` is by the clock of this Mac: the app asks no time server. If a user changes the
/// clock, the user sees only their own data early.
pub(crate) fn season(today: Day) -> Option<i32> {
    match (today.month, today.day) {
        (12, _) => Some(today.year),
        (1, 1..=7) => Some(today.year - 1),
        _ => None,
    }
}

/// `part` as a percentage of `whole`, at most 100. The product is in `u128`, so no count
/// overflows it.
fn percent_of(part: u64, whole: u64) -> u32 {
    let percent = u128::from(part) * 100 / u128::from(whole.max(1));
    u32::try_from(percent.min(100)).unwrap_or(100)
}

pub(crate) fn has_review(figures: &Figures) -> bool {
    ryn_api::stats::has_review(figures.seconds, figures.finished.len() as u32)
}

pub(crate) fn year_figures(zone: &dyn Zone, facts: &Facts, year: i32, today: Day) -> Figures {
    figures(zone, facts, StatsRange::Year, Day::new(year, 1, 1), today)
}

/// The cards of `year`, or `None` for a year without a review. `highlights` are the
/// highlights of the books of `facts`, by date, and `words` the terms of My Words of the
/// scope. `book` gives the book of an index of [`Facts::books`], with its finish day.
pub(crate) fn review(
    zone: &dyn Zone,
    facts: &Facts,
    highlights: &[FactHighlight],
    words: &[super::figures::FactWord],
    year: i32,
    today: Day,
    book: &dyn Fn(usize, Option<Day>) -> ReviewBook,
) -> Option<YearReview> {
    let f = year_figures(zone, facts, year, today);
    if !has_review(&f) {
        return None;
    }
    let time = estimate(facts, &f.finished);
    let finished_book = |fin: &Finish| book(fin.book, Some(fin.day));
    // The covers of a card: distinct books, the latest finished first.
    let covers = |list: &mut dyn Iterator<Item = &Finish>, n: usize| -> Vec<ReviewBook> {
        let mut seen = Vec::new();
        let mut out = Vec::new();
        for fin in list {
            if !seen.contains(&fin.book) {
                seen.push(fin.book);
                out.push(finished_book(fin));
            }
            if out.len() == n {
                break;
            }
        }
        out
    };
    let mut cards = Vec::new();
    cards.push(ReviewCard::Totals {
        seconds: time.seconds,
        finished: f.finished.len() as u32,
        pages: f.pages,
        covers: covers(&mut f.finished.iter(), 3),
    });

    if f.finished.len() >= 2
        && let (Some(last), Some(first)) = (f.finished.first(), f.finished.last())
    {
        cards.push(ReviewCard::FirstLast {
            first: finished_book(first),
            last: finished_book(last),
        });
    }

    let top_author = time
        .authors
        .by_time
        .first()
        .filter(|e| e.seconds > 0)
        .or(time.authors.by_books.first())
        .cloned();
    if let Some(author) = &top_author {
        // Each author of the estimate has a book finished in the year.
        let mut theirs = f
            .finished
            .iter()
            .filter(|fin| facts.books[fin.book].authors.contains(&author.key));
        let shown = covers(&mut theirs, ryn_api::stats::CARD_GRID_COVERS);
        cards.push(ReviewCard::TopAuthor {
            name: author.name.clone(),
            seconds: author.seconds,
            books: author.books,
            covers: shown,
        });
    }

    let by_time = time.genres.by_time.first().is_some_and(|e| e.seconds > 0);
    let genres = if by_time {
        &time.genres.by_time
    } else {
        &time.genres.by_books
    };
    if let Some(genre) = genres.first() {
        let share = if by_time {
            percent_of(genre.seconds, time.seconds)
        } else {
            percent_of(
                u64::from(genre.books),
                u64::try_from(f.finished.len()).unwrap_or(u64::MAX),
            )
        };
        cards.push(ReviewCard::TopGenre {
            name: genre.name.clone(),
            seconds: genre.seconds,
            books: genre.books,
            share,
            top: genres.iter().take(4).cloned().collect(),
        });
    }

    let longest = f
        .finished
        .iter()
        .filter_map(|fin| {
            facts.books[fin.book]
                .pages
                .filter(|p| *p > 0)
                .map(|p| (p, fin))
        })
        .max_by(|a, b| a.0.cmp(&b.0).then(b.1.day.cmp(&a.1.day)));
    if let Some((pages, fin)) = longest {
        cards.push(ReviewCard::LongestBook {
            book: finished_book(fin),
            pages,
        });
    }

    let fastest = f
        .finished
        .iter()
        .filter_map(|fin| {
            let started = fin.started?;
            let days = fin.day.days_from_epoch() - started.days_from_epoch() + 1;
            (days >= 1).then_some((day_count(days), started, fin))
        })
        .min_by(|a, b| {
            a.0.cmp(&b.0)
                .then(
                    facts.books[b.2.book]
                        .pages
                        .cmp(&facts.books[a.2.book].pages),
                )
                .then(b.2.day.cmp(&a.2.day))
        });
    if let Some((days, started, fin)) = fastest {
        cards.push(ReviewCard::FastestFinish {
            book: finished_book(fin),
            days,
            started,
            pages: facts.books[fin.book].pages,
        });
    }

    let best = f
        .finished
        .iter()
        .filter_map(|fin| fin.rating.filter(|r| *r > 0))
        .max();
    if let Some(rating) = best {
        let mut top = f.finished.iter().filter(|fin| fin.rating == Some(rating));
        let first = top
            .next()
            .expect("`best` is the rating of a book of this list");
        // The other books with the rating: a book read twice is no other book.
        let others: Vec<&Finish> = top.filter(|fin| fin.book != first.book).collect();
        let mut other_books: Vec<usize> = others.iter().map(|fin| fin.book).collect();
        other_books.sort_unstable();
        other_books.dedup();
        let mut rest = others.iter().copied();
        cards.push(ReviewCard::HighestRated {
            book: finished_book(first),
            rating,
            others: other_books.len() as u32,
            // The other books with the rating, after `book`: the grid of the card shows
            // them all, up to its size (`docs/reading/stats.md`, "The grid of a card").
            covers: covers(&mut rest, ryn_api::stats::CARD_GRID_COVERS - 1),
        });
    }

    // Only highlights with a text count: a mark without text gives no quote, and the book
    // with the most of them would drop the card.
    let mut marks: HashMap<usize, Vec<usize>> = HashMap::new();
    for (i, h) in highlights.iter().enumerate() {
        if day_of(zone, h.created).year == year && !h.text.trim().is_empty() {
            marks.entry(h.book).or_default().push(i);
        }
    }
    let most = marks.iter().max_by(|a, b| {
        a.1.len().cmp(&b.1.len()).then_with(|| {
            let last = |v: &Vec<usize>| {
                highlights[*v.last().expect("a list of marks holds at least one")].created
            };
            last(a.1).cmp(&last(b.1))
        })
    });
    if let Some((&b, list)) = most {
        let pick = list
            .iter()
            .copied()
            .find(|&i| (QUOTE_MIN..=QUOTE_MAX).contains(&highlights[i].text.trim().chars().count()))
            .or_else(|| {
                list.iter()
                    .copied()
                    .min_by_key(|&i| highlights[i].text.trim().chars().count())
            });
        if let Some(i) = pick {
            let h = &highlights[i];
            cards.push(ReviewCard::MostHighlighted {
                book: book(b, None),
                highlights: list.len() as u32,
                quote: quote(&h.text),
                made: day_of(zone, h.created),
            });
        }
    }

    if let Some(streak) = f.longest_streak.filter(|s| s.days >= 2) {
        cards.push(ReviewCard::LongestStreak { streak });
    }

    if f.seconds >= WHEN_MIN_SECONDS {
        let month_seconds: Vec<u64> = f.bars.iter().map(|b| b.seconds).collect();
        let busiest = (0..month_seconds.len())
            .max_by(|&a, &b| month_seconds[a].cmp(&month_seconds[b]).then(b.cmp(&a)))
            .unwrap_or(0);
        cards.push(ReviewCard::When {
            // The bars of a year are its 12 months.
            busiest_month: busiest as u8 + 1,
            month_seconds,
            favourite_hour: f.busiest_hour.unwrap_or(0),
            by_hour: f.by_hour.clone(),
        });
    }

    let mut words: Vec<&super::figures::FactWord> = words
        .iter()
        .filter(|w| day_of(zone, w.saved_at).year == year)
        .collect();
    words.sort_by_key(|w| w.saved_at);
    if let Some(first) = words.first() {
        cards.push(ReviewCard::WordsSaved {
            count: words.len() as u32,
            first: first.term.clone(),
            first_book: first.book_title.clone(),
            sample: words.iter().take(6).map(|w| w.term.clone()).collect(),
        });
    }

    let top_genre = time
        .genres
        .by_time
        .first()
        .filter(|e| e.seconds > 0)
        .or(time.genres.by_books.first())
        .map(|e| e.name.clone());
    cards.push(ReviewCard::Summary {
        seconds: time.seconds,
        finished: f.finished.len() as u32,
        pages: f.pages,
        longest_streak: f.longest_streak.map(|s| s.days),
        top_author: top_author.map(|a| a.name),
        top_genre,
        covers: covers(&mut f.finished.iter(), ryn_api::stats::SUMMARY_COVERS),
    });
    let shelf = shelf_months(zone, facts, highlights, year, &f.finished, &finished_book);
    let authors = review_authors(zone, facts, year, &f.finished);
    Some(YearReview {
        year,
        cards,
        shelf,
        authors,
    })
}

/// The authors of the card "Authors": each author of each book read in `year`, with time
/// read in the year or finished in the year, once. Two names that differ only in case or
/// in spaces at the ends are one author. The names are of the authors with the most time
/// read in the year, then in the order of their names. `None` for a year without an author.
fn review_authors(
    zone: &dyn Zone,
    facts: &Facts,
    year: i32,
    finished: &[Finish],
) -> Option<ReviewAuthors> {
    let mut seconds: HashMap<usize, u64> = HashMap::new();
    for s in &facts.sessions {
        if day_of(zone, s.started).year == year {
            *seconds.entry(s.book).or_default() += s.seconds;
        }
    }
    for fin in finished.iter().filter(|fin| fin.day.year == year) {
        seconds.entry(fin.book).or_default();
    }
    // The key of an author, with its name as the first book gives it, and its time.
    let mut authors: HashMap<String, (String, u64)> = HashMap::new();
    let mut books: Vec<_> = seconds.into_iter().collect();
    books.sort_unstable();
    for (book, time) in books {
        let Some(fact) = facts.books.get(book) else {
            continue;
        };
        for name in fact.authors.iter().map(|a| a.trim()) {
            if name.is_empty() || ryn_store::is_unknown_author(name) {
                continue;
            }
            let entry = authors
                .entry(name.to_lowercase())
                .or_insert_with(|| (name.to_owned(), 0));
            entry.1 = entry.1.saturating_add(time);
        }
    }
    if authors.is_empty() {
        return None;
    }
    let mut ranked: Vec<(String, u64)> = authors.into_values().collect();
    ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    Some(ReviewAuthors {
        count: u32::try_from(ranked.len()).unwrap_or(u32::MAX),
        names: ranked
            .into_iter()
            .take(ryn_api::stats::REVIEW_AUTHOR_NAMES)
            .map(|(name, _)| name)
            .collect(),
    })
}

/// The shelf of the story: each month with a finished book, January first. A book read
/// twice in the year stands at its latest finish. A month keeps the
/// [`ryn_api::stats::SHELF_MONTH_BOOKS`] books that mattered most: the highest rating, then
/// the most highlights with text made in the year, then the most time read in the year,
/// then the latest finish. They stand in the order of their finish.
fn shelf_months(
    zone: &dyn Zone,
    facts: &Facts,
    highlights: &[FactHighlight],
    year: i32,
    finished: &[Finish],
    book: &dyn Fn(&Finish) -> ReviewBook,
) -> Vec<ShelfMonth> {
    let mut marks: HashMap<usize, u32> = HashMap::new();
    for h in highlights {
        if day_of(zone, h.created).year == year && !h.text.trim().is_empty() {
            *marks.entry(h.book).or_default() += 1;
        }
    }
    let mut seconds: HashMap<usize, u64> = HashMap::new();
    for s in &facts.sessions {
        if day_of(zone, s.started).year == year {
            *seconds.entry(s.book).or_default() += s.seconds;
        }
    }
    // `finished` is the latest first: the first finish of a book is its latest.
    let mut seen = Vec::new();
    let mut by_month: [Vec<&Finish>; 12] = Default::default();
    for fin in finished {
        if fin.day.year == year && !seen.contains(&fin.book) {
            seen.push(fin.book);
            if let Some(month) = by_month.get_mut(usize::from(fin.day.month).wrapping_sub(1)) {
                month.push(fin);
            }
        }
    }
    let mut out = Vec::new();
    for (m, mut list) in by_month.into_iter().enumerate() {
        if list.is_empty() {
            continue;
        }
        let rank = |fin: &&Finish| {
            (
                fin.rating.unwrap_or(0),
                marks.get(&fin.book).copied().unwrap_or(0),
                seconds.get(&fin.book).copied().unwrap_or(0),
                fin.day,
            )
        };
        list.sort_by_key(|fin| std::cmp::Reverse(rank(fin)));
        let more = list.len().saturating_sub(ryn_api::stats::SHELF_MONTH_BOOKS);
        list.truncate(ryn_api::stats::SHELF_MONTH_BOOKS);
        list.sort_by_key(|fin| (fin.day, fin.read));
        out.push(ShelfMonth {
            month: m as u8 + 1,
            books: list.into_iter().map(book).collect(),
            more: u32::try_from(more).unwrap_or(u32::MAX),
        });
    }
    out
}

/// A highlight as a quote: one line, at most [`QUOTE_MAX`] characters.
fn quote(text: &str) -> String {
    let one: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if one.chars().count() <= QUOTE_MAX {
        return one;
    }
    let cut: String = one.chars().take(QUOTE_MAX - 1).collect();
    let cut = cut.rsplit_once(' ').map(|(a, _)| a).unwrap_or(&cut);
    format!("{cut}…")
}

#[cfg(test)]
#[path = "review_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "review_shelf_tests.rs"]
mod shelf_tests;

#[cfg(test)]
#[path = "review_authors_tests.rs"]
mod authors_tests;

#[cfg(test)]
#[path = "review_panic_tests.rs"]
mod panic_tests;

#[cfg(test)]
#[path = "review_rated_others_tests.rs"]
mod rated_others_tests;

#[cfg(test)]
#[path = "review_estimate_tests.rs"]
mod estimate_tests;
