//! The end of the app against a model of the end before the changes had an order.

use std::collections::HashSet;

use ryn_api::{BookId, HighlightColor, LibraryId};

use super::*;

const LIMIT: u64 = 30_000;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Kind {
    Place,
    Mark,
    ReaderColour(u8),
    ReaderDelete(u8),
    Colour(u8),
    Note(u8),
    Delete(u8),
    Covers(&'static [u8]),
    Details(&'static [u8]),
    Voice,
    Words(&'static [u8]),
    Fonts,
    Speed,
    Status,
    Rating,
    Merge,
    HeldRemoval,
    Server,
    Switch,
}

use Kind::*;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Store {
    kind: Kind,
    /// `None`: it never ends.
    takes: Option<u64>,
    /// `None`: the background call does not begin.
    call: Option<u64>,
}

impl Store {
    fn touched(&self) -> Touched {
        let library = LibraryId("lib".into());
        let field = |field| Touched::fields(&library, [BookId(1)], vec![field]);
        let target = BookTarget {
            library: library.clone(),
            book: BookId(1),
        };
        let edit = |id: u8, change| Touched::highlight_edit(&target, &id.to_string(), &change);
        let ids = |books: &[u8]| -> Vec<_> {
            books.iter().map(|book| BookId(u64::from(*book))).collect()
        };
        match self.kind {
            Place | Switch => Touched::default(),
            Server => Touched::server(),
            Mark => Touched::mark(&library, BookId(1)),
            Colour(id) | ReaderColour(id) => edit(id, HighlightChange::color(HighlightColor::Blue)),
            Note(id) => edit(id, HighlightChange::note(Some("a note".into()))),
            Delete(id) | ReaderDelete(id) => Touched::highlight(&target, &id.to_string()),
            Covers(books) => Touched::covers(&library, &ids(books)),
            Details(books) => {
                let field = DetailField::Description;
                let pick = |book| FieldPick { book, field };
                let picks: Vec<_> = ids(books).into_iter().map(pick).collect();
                Touched::found_details(&library, &picks)
            }
            Voice => Touched::voice(&library, BookId(1)),
            Words(words) => {
                let words = words.iter().map(|word| format!("word{word}"));
                Touched::words(&words.collect::<Vec<_>>())
            }
            Fonts => Touched::fonts(),
            Speed => Touched::listen_speed(),
            Status => field(BookField::Status),
            Rating => field(BookField::Rating),
            Merge | HeldRemoval => Touched::whole_books(&library, [BookId(1)]),
        }
    }

    fn at_end(&self) -> AtEnd {
        match self.kind {
            Place | Mark | ReaderColour(_) | ReaderDelete(_) => AtEnd::InTurn,
            Speed | Status | Words(_) | Fonts | Server => AtEnd::Beside { has_limit: true },
            Colour(_) | Note(_) | Delete(_) | Covers(_) | Details(_) | Voice | Rating | Merge => {
                AtEnd::Beside { has_limit: false }
            }
            HeldRemoval => AtEnd::Last,
            Switch => AtEnd::Switch,
        }
    }

    fn values(&self) -> Vec<(u8, &'static str)> {
        let of = |things: &[u8], value| things.iter().map(|thing| (*thing, value)).collect();
        match self.kind {
            Colour(id) | ReaderColour(id) => vec![(id, "colour")],
            Note(id) => vec![(id, "note")],
            Delete(id) | ReaderDelete(id) => vec![(id, "colour"), (id, "note")],
            Covers(books) => of(books, "cover"),
            Details(books) => of(books, "description"),
            Voice => vec![(1, "voice")],
            Words(words) => of(words, "word"),
            Fonts => vec![(1, "font"), (2, "font")],
            Speed => vec![(1, "speed")],
            Status => vec![(1, "status")],
            Rating => vec![(1, "rating")],
            Server => vec![(1, "server"), (2, "server")],
            Place | Mark | Merge | HeldRemoval | Switch => Vec::new(),
        }
    }

    fn may_write_a_value_of(&self, older: &Store) -> bool {
        let values = self.values();
        older.values().iter().any(|value| values.contains(value))
    }

    /// The font can be one of many, and so can the setting of the server.
    fn writes_each_value_of(&self, older: &Store) -> bool {
        let values = self.values();
        !matches!(self.kind, Fonts | Server)
            && !older.values().is_empty()
            && older.values().iter().all(|value| values.contains(value))
    }
}

/// The stores in the order of their ends, and the time when the app ended.
#[derive(Debug, Default, PartialEq)]
struct Kept {
    stored: Vec<usize>,
    ended: Option<u64>,
    /// Each begun change that got another server than the one that the user saw.
    astray: Vec<usize>,
}

thread_local! {
    static CALLED: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) };
}

struct AfterSwitches(usize);

impl ChosenServer for AfterSwitches {
    fn run(&self, work: Box<dyn FnOnce() + '_>) {
        CALLED.set(Some(self.0));
        work();
        CALLED.set(None);
    }

    fn computer(&self) -> Option<String> {
        Some(self.0.to_string())
    }
}

fn called(begun: Begun) -> Option<usize> {
    let mut called = None;
    begun.server?.run(Box::new(|| called = CALLED.get()));
    called
}

struct Busy {
    actor: usize,
    store: usize,
    until: Option<u64>,
}

fn next_time(now: u64, times: impl IntoIterator<Item = Option<u64>>) -> Option<u64> {
    times.into_iter().flatten().filter(|time| *time > now).min()
}

fn kept(stores: &[Store], quit: u64, ends_first: bool) -> Kept {
    kept_by(None, stores, quit, ends_first)
}

/// `waits`: a quit waits for each store before the end of the app, with the limit of a store or
/// without it.
fn kept_by(waits: Option<bool>, stores: &[Store], quit: u64, ends_first: bool) -> Kept {
    let origin = Instant::now();
    let at = |time: u64| origin + Duration::from_millis(time);
    let time = |at: Instant| (at - origin).as_nanos().div_ceil(1_000_000) as u64;
    let push = |list: &mut List, store: &Store| {
        list.push(store.touched(), store.at_end(), Box::new(|_| {}));
    };
    let mut list = List {
        open: Vec::new(),
        last_id: 0,
        limit: Duration::from_millis(LIMIT),
        last_end: None,
        on_change: None,
        switches: 0,
        left: None,
        detail_writes: DetailWrites::default(),
    };
    let after =
        |switches| -> Option<Arc<dyn ChosenServer>> { Some(Arc::new(AfterSwitches(switches))) };
    let (mut switched, mut switched_before_quit) = (0, 0);
    let is_held = |store: &&Store| store.at_end() == AtEnd::Last;
    for store in stores.iter().filter(|store| !is_held(store)) {
        push(&mut list, store);
    }
    let count = stores.len();
    let mut kept = Kept::default();
    let mut busy: Vec<Busy> = Vec::new();
    let mut now = 0;
    let of = OpenStores::default();
    let awaited = waits.map_or(Vec::new(), |has_limit| {
        let store = |id| StoreAtEnd {
            id,
            stores: of.clone(),
        };
        let ids = 0..count as u64;
        ids.map(|id| Awaited {
            store: store(id),
            has_limit,
        })
        .collect()
    });
    let mut begun_by_quit = vec![None; count];
    let mut ends_at = waits.is_none().then_some(quit);
    loop {
        while let Some(one) = busy.iter().position(|busy| busy.until == Some(now)) {
            let ended = busy.remove(one).store;
            list.end(ended as u64, at(now));
            kept.stored.push(ended);
            if stores[ended].kind == Switch {
                switched += 1;
                list.show_switch(after(switched));
            }
        }
        let mut looks_again = None;
        if now >= quit && ends_at.is_none() {
            list.last_end = list.last_end.or(Some(at(now)));
            let look = list.quit_looks(&awaited, at(now));
            if look.goes_on {
                ends_at = Some(now);
            }
            for store in look.begin {
                begun_by_quit[store as usize] = Some(now);
            }
            looks_again = look.again.map(time);
        }
        if ends_at == Some(now) {
            list.last_end = Some(at(now));
            switched_before_quit = switched;
            for store in stores.iter().filter(is_held) {
                push(&mut list, store);
            }
        }
        let is_over = |list: &List| {
            let ends = list.app_ends_at(at(now));
            ends_at.is_some_and(|end| now >= end) && ends.is_some_and(|ends| ends <= at(now))
        };
        if is_over(&list) {
            kept.ended = Some(now);
            return kept;
        }
        let mut wakes = vec![(now < quit).then_some(quit), looks_again];
        let mut actors: Vec<usize> = (0..3 * count).collect();
        actors.rotate_left(if ends_first { count } else { 0 });
        let (mut goes_on, mut looks_at_change) = (true, false);
        while std::mem::take(&mut goes_on) {
            for &actor in &actors {
                let store = actor % count;
                let (by, begins) = match actor / count {
                    0 => (RunBy::Call, stores[store].call),
                    1 => (RunBy::End, ends_at),
                    _ => (RunBy::End, begun_by_quit[store]),
                };
                wakes.push(begins);
                let is_busy = busy.iter().any(|busy| busy.actor == actor);
                if is_busy || begins.is_none_or(|begins| begins > now) {
                    continue;
                }
                let Some(position) = list.position(store as u64) else {
                    continue;
                };
                match list.next(position, by, at(now), after(switched).as_ref()) {
                    Err(until) => wakes.push(until.map(time)),
                    Ok(next) => {
                        let begun = list.begin(next, by, at(now)).unwrap();
                        let store = begun.id as usize;
                        let seen = match stores[store].kind {
                            Switch => None,
                            HeldRemoval => Some(switched_before_quit),
                            _ => Some(0),
                        };
                        if called(begun) != seen {
                            kept.astray.push(store);
                        }
                        let until = stores[store].takes.map(|takes| now + takes);
                        busy.push(Busy {
                            actor,
                            store,
                            until,
                        });
                        goes_on = true;
                        looks_at_change = ends_at.is_none() && now >= quit;
                    }
                }
            }
        }
        if looks_at_change {
            continue;
        }
        if is_over(&list) {
            kept.ended = Some(now);
            return kept;
        }
        wakes.extend(busy.iter().map(|busy| busy.until));
        if ends_at.is_some_and(|end| now >= end) {
            wakes.push(list.app_ends_at(at(now)).map(time));
        }
        match next_time(now, wakes) {
            Some(next) => now = next,
            None => return kept,
        }
    }
}

/// Before, a store waited only for the older changes of the same field, the end ran only the
/// stores of `is_listed`, and the held removals came after it.
struct Before<'a> {
    stores: &'a [Store],
    ended: Vec<bool>,
    locked: Vec<Option<usize>>,
    busy: Vec<Busy>,
}

struct Actor {
    id: usize,
    begins: u64,
    runs: Vec<usize>,
    is_end: bool,
    /// Each store that it runs now, with the number of its older ones that it looked at.
    stack: Vec<(usize, usize)>,
    done: usize,
}

fn is_listed(store: &Store) -> bool {
    store.at_end() == AtEnd::InTurn || matches!(store.kind, Status | Rating)
}

impl Before<'_> {
    fn waits_for(&self, store: usize) -> Vec<usize> {
        let is_field = |kind| matches!(kind, Status | Rating);
        let kind = self.stores[store].kind;
        let older = (0..store).filter(|older| is_field(kind) && self.stores[*older].kind == kind);
        older.collect()
    }

    fn go_on(&mut self, actor: &mut Actor, now: u64) {
        while actor.begins <= now && !self.busy.iter().any(|busy| busy.actor == actor.id) {
            let Some((store, looked)) = actor.stack.last_mut() else {
                match actor.runs.get(actor.done) {
                    Some(next) => actor.stack.push((*next, 0)),
                    None => return,
                }
                continue;
            };
            let (store, before) = (*store, self.waits_for(*store));
            if self.ended[store] {
                actor.stack.pop();
                actor.done += usize::from(actor.stack.is_empty());
            } else if self.locked[store].is_some_and(|by| by != actor.id) {
                return;
            } else if let Some(older) = before.get(*looked) {
                self.locked[store] = Some(actor.id);
                *looked += 1;
                actor.stack.push((*older, 0));
            } else {
                self.locked[store] = Some(actor.id);
                self.busy.push(Busy {
                    actor: actor.id,
                    store,
                    until: self.stores[store].takes.map(|takes| now + takes),
                });
            }
        }
    }
}

fn kept_before(stores: &[Store], quit: u64) -> Kept {
    let mut before = Before {
        stores,
        ended: vec![false; stores.len()],
        locked: vec![None; stores.len()],
        busy: Vec::new(),
    };
    let actor = |id, begins, runs, is_end| Actor {
        id,
        begins,
        runs,
        is_end,
        stack: Vec::new(),
        done: 0,
    };
    let calls = stores.iter().enumerate();
    let calls = calls.filter_map(|(id, store)| Some(actor(id, store.call?, vec![id], false)));
    let mut actors: Vec<Actor> = calls.collect();
    let (mut kept, mut now, mut last_end, mut is_after) = (Kept::default(), 0, quit, false);
    loop {
        while let Some(one) = before.busy.iter().position(|busy| busy.until == Some(now)) {
            let ended = before.busy.remove(one).store;
            before.ended[ended] = true;
            kept.stored.push(ended);
        }
        if now == quit {
            let listed = |id: &usize| is_listed(&stores[*id]) && !before.ended[*id];
            let (in_turn, beside): (Vec<_>, Vec<_>) = (0..stores.len())
                .filter(listed)
                .partition(|id| stores[*id].at_end() == AtEnd::InTurn);
            actors.push(actor(100, quit, in_turn, true));
            let beside = beside.into_iter();
            actors.extend(beside.map(|id| actor(101 + id, quit, vec![id], true)));
        }
        for actor in &mut actors {
            let done = actor.done;
            before.go_on(actor, now);
            if actor.is_end && actor.done > done {
                last_end = now;
            }
        }
        let open = actors.iter().filter(|actor| actor.is_end);
        let open: Vec<usize> = open
            .flat_map(|actor| &actor.runs[actor.done..])
            .copied()
            .collect();
        let has_limit = |id: &usize| stores[*id].kind != Rating;
        if now >= quit && !is_after {
            let is_silent = now >= last_end + LIMIT && open.iter().all(has_limit);
            if open.is_empty() || is_silent {
                is_after = true;
                actors.retain(|actor| !actor.is_end);
                let held = (0..stores.len()).filter(|id| stores[*id].kind == HeldRemoval);
                actors.push(actor(200, now, held.collect(), true));
                continue;
            }
        } else if is_after && open.is_empty() {
            kept.ended = Some(now);
            return kept;
        }
        let mut wakes: Vec<_> = before.busy.iter().map(|busy| busy.until).collect();
        wakes.extend(actors.iter().map(|actor| Some(actor.begins)));
        wakes.push(Some(quit));
        if now >= quit && !is_after {
            wakes.push(open.iter().all(has_limit).then_some(last_end + LIMIT));
        }
        match next_time(now, wakes) {
            Some(next) => now = next,
            None => return kept,
        }
    }
}

const KINDS: [Kind; 25] = [
    Place,
    Mark,
    ReaderColour(1),
    ReaderDelete(1),
    Colour(1),
    Colour(2),
    Note(1),
    Delete(1),
    Covers(&[1, 2, 3]),
    Covers(&[1]),
    Covers(&[3, 4]),
    Details(&[1, 2]),
    Details(&[2]),
    Voice,
    Words(&[1, 2]),
    Words(&[1]),
    Words(&[2, 3]),
    Fonts,
    Speed,
    Status,
    Rating,
    Merge,
    HeldRemoval,
    Server,
    Switch,
];

const FAST: Option<u64> = Some(100);
const SLOW: Option<u64> = Some(7_000);
const OVER_THE_LIMIT: Option<u64> = Some(40_000);
const NEVER: Option<u64> = None;

const QUITS: [u64; 3] = [0, 10_500, 45_000];

/// No two ends come at the same time.
fn case(stores: &[Store]) -> Option<Vec<Store>> {
    let is_held = |store: &Store| store.kind == HeldRemoval;
    if !stores.is_sorted_by_key(is_held) {
        return None;
    }
    let apart = (0..).zip(stores).map(|(at, store)| Store {
        kind: store.kind,
        takes: store.takes.map(|takes| takes + 13 * at + 7 * at * at),
        call: store.call.map(|call| call + at),
    });
    Some(apart.collect())
}

fn check(stores: &[Store], quit: u64) {
    let before = kept_before(stores, quit);
    for ends_first in [false, true] {
        let after = kept(stores, quit, ends_first);
        let text = || format!("{stores:?}, quit at {quit}: before {before:?}, after {after:?}");
        assert!(after.astray.is_empty(), "{}", text());
        let is_over = |store: &Store| store.takes >= OVER_THE_LIMIT;
        let is_written_again = |older: usize| {
            let mut newer = after.stored.iter().filter(|newer| **newer > older);
            newer.any(|newer| stores[*newer].writes_each_value_of(&stores[older]))
        };
        let has_a_third = stores.len() > 2;
        for (at, store) in stores.iter().enumerate() {
            if after.stored.contains(&at) {
                continue;
            }
            let has_no_limit = store.at_end() == AtEnd::Beside { has_limit: false };
            let was_kept = before.stored.contains(&at);
            let is_needless = stores.iter().any(is_over) && is_written_again(at);
            let mut older = stores[..at].iter();
            let waited = has_a_third || older.any(|older| store.may_write_a_value_of(older));
            let is_past_the_limit = is_over(store) && !has_no_limit && waited;
            assert!(
                !was_kept || is_needless || is_past_the_limit,
                "lost {at}: {}",
                text()
            );
            let must_end = has_no_limit && store.takes.is_some() && after.ended.is_some();
            assert!(!must_end || is_written_again(at), "lost {at}: {}", text());
        }
        let at = |kept: &Kept, store| kept.stored.iter().position(|one| *one == store);
        for newer in 0..stores.len() {
            for older in 0..newer {
                let keeps_newer = at(&before, newer) > at(&before, older);
                let is_older_last =
                    at(&after, newer).is_some_and(|at_newer| at(&after, older) > Some(at_newer));
                let is_one = stores[newer].may_write_a_value_of(&stores[older]);
                // The end waits for the older one, or a third change keeps the app open.
                let is_open = has_a_third || !stores[newer].writes_each_value_of(&stores[older]);
                let is_kept = is_over(&stores[older]) && is_open;
                let is_wrong = is_one && keeps_newer && is_older_last && !is_kept;
                assert!(!is_wrong, "{}", text());
            }
        }
        let holds_the_end = |store: &Store| {
            let has_limit = matches!(
                store.at_end(),
                AtEnd::Beside { has_limit: true } | AtEnd::InTurn | AtEnd::Switch
            );
            store.takes.is_none() && !has_limit
        };
        if !stores.iter().any(holds_the_end) {
            let takes: u64 = stores.iter().filter_map(|store| store.takes).sum();
            let ended = after.ended.unwrap_or(u64::MAX);
            assert!(ended <= quit + takes + 3 * LIMIT, "{}", text());
        }
    }
}

/// All that the end of the app and `check` read of two kinds. The tests check one pair of each
/// relation: a value that is missing here hides the pairs that differ in it.
#[derive(Clone, PartialEq)]
struct Relation {
    at_ends: [AtEnd; 2],
    are_of_fields: [bool; 2],
    touches: bool,
    writes_all: bool,
    may_write_a_value: bool,
    writes_each_value: bool,
}

fn relation(older: Kind, newer: Kind) -> Relation {
    let store = |kind| Store {
        kind,
        takes: NEVER,
        call: None,
    };
    let (older, newer) = (store(older), store(newer));
    let (before, after) = (older.touched(), newer.touched());
    Relation {
        at_ends: [older.at_end(), newer.at_end()],
        are_of_fields: [before.is_of_fields(), after.is_of_fields()],
        touches: after.touches(&before, |_| true),
        writes_all: after.writes_all_of(&before, |_| true),
        may_write_a_value: newer.may_write_a_value_of(&older),
        writes_each_value: newer.writes_each_value_of(&older),
    }
}

fn relations() -> Vec<Vec<usize>> {
    let mut known: Vec<Relation> = Vec::new();
    let mut number = |older, newer| {
        let relation = relation(older, newer);
        let at = known.iter().position(|one| *one == relation);
        at.unwrap_or_else(|| {
            known.push(relation);
            known.len() - 1
        })
    };
    let of_older = |older| KINDS.iter().map(|newer| number(older, *newer)).collect();
    KINDS.into_iter().map(of_older).collect()
}

const TAKES: [Option<u64>; 4] = [FAST, SLOW, OVER_THE_LIMIT, NEVER];
const CALLS: [Option<u64>; 3] = [Some(0), Some(1_000), None];

fn timed(kind: Kind, time: usize) -> Store {
    let call = match kind {
        HeldRemoval => None,
        _ => CALLS[time / TAKES.len() % CALLS.len()],
    };
    Store {
        kind,
        takes: TAKES[time % TAKES.len()],
        call,
    }
}

const TIMES: usize = TAKES.len() * CALLS.len();

fn check_pairs(quit: u64) {
    let relations = relations();
    let mut checked = HashSet::new();
    for (older, newer) in (0..KINDS.len()).flat_map(|a| (0..KINDS.len()).map(move |b| (a, b))) {
        if !checked.insert(relations[older][newer]) {
            continue;
        }
        for times in 0..TIMES.pow(2) {
            let pair = [
                timed(KINDS[older], times / TIMES),
                timed(KINDS[newer], times % TIMES),
            ];
            if let Some(stores) = case(&pair) {
                check(&stores, quit);
            }
        }
    }
}

#[test]
fn the_end_keeps_each_of_two_changes_and_their_order_if_the_user_quits_at_once() {
    check_pairs(QUITS[0]);
}

#[test]
fn the_end_keeps_each_of_two_changes_and_their_order_if_the_user_quits_after_the_slow_ones() {
    check_pairs(QUITS[1]);
}

#[test]
fn the_end_keeps_each_of_two_changes_and_their_order_if_the_user_quits_after_the_limit() {
    check_pairs(QUITS[2]);
}

#[test]
fn the_end_keeps_each_of_three_changes_and_their_order() {
    let relations = relations();
    let mut checked = HashSet::new();
    let count = KINDS.len();
    let mut times = 0;
    for number in 0..count.pow(3) {
        let [a, b, c] = [
            number / count.pow(2),
            number / count % count,
            number % count,
        ];
        if !checked.insert([relations[a][b], relations[a][c], relations[b][c]]) {
            continue;
        }
        for _ in 0..4 {
            times += 1009;
            let of = |place: u32| times / TIMES.pow(place) % TIMES;
            let stores = [
                timed(KINDS[a], of(0)),
                timed(KINDS[b], of(1)),
                timed(KINDS[c], of(2)),
            ];
            if let Some(stores) = case(&stores) {
                check(&stores, QUITS[times / TIMES.pow(3) % QUITS.len()]);
            }
        }
    }
}

fn kept_of(changes: &[(Kind, u64)], quit: u64) -> (Vec<usize>, u64) {
    let store = |(at, (kind, takes)): (u64, &(Kind, u64))| Store {
        kind: *kind,
        takes: Some(*takes),
        call: Some(1_000 * at),
    };
    let stores: Vec<_> = (0..).zip(changes).map(store).collect();
    let kept = kept(&stores, quit, false);
    (kept.stored, kept.ended.unwrap())
}

#[test]
fn the_end_waits_for_running_covers_if_a_newer_change_writes_less() {
    let covers = Covers(&[1, 2, 3]);
    let kept = |newer| kept_of(&[(covers, 50_000), (newer, 100)], 2_000);
    assert_eq!(kept(Voice), (vec![1, 0], 50_000));
    assert_eq!(kept(Details(&[1])), (vec![1, 0], 50_000));
    assert_eq!(kept(Covers(&[1])), (vec![1, 0], 50_000));
    assert_eq!(kept(covers), (vec![1], 30_100));
    let changes = [(Details(&[1, 2]), 7_000), (covers, 40_000), (Voice, 100)];
    assert_eq!(kept_of(&changes, 45_000), (vec![2, 0, 1], 45_000));
}

#[test]
fn the_end_waits_for_words_and_fonts_that_a_newer_change_does_not_write() {
    let kept = |older, newer| kept_of(&[(older, 35_000), (newer, 100)], 10_000);
    let words = Words(&[1, 2]);
    assert_eq!(kept(words, Words(&[1])), (vec![1, 0], 35_000));
    assert_eq!(kept(words, Words(&[2, 3])), (vec![1, 0], 35_000));
    assert_eq!(kept(Fonts, Fonts), (vec![1, 0], 35_000));
    assert_eq!(kept(words, words), (vec![1], 30_100));
}

#[test]
fn many_changes_that_hang_add_no_limit_each_to_the_end() {
    for kind in [Speed, ReaderColour(1), Place] {
        let hangs = Store {
            kind,
            takes: NEVER,
            call: Some(0),
        };
        let ends = |count| {
            let stores = case(&vec![hangs; count]).unwrap();
            kept(&stores, 0, false).ended.unwrap()
        };
        assert_eq!(ends(1), LIMIT);
        // The first one hangs for the limit, each later one for a quarter of the wait before it
        // (40 s in all), and the last one gets the limit again.
        let ends = ends(10);
        assert!(ends < 71_000, "{kind:?}: {ends}");
    }
}

fn stores(changes: &[(Kind, Option<u64>, Option<u64>)]) -> Vec<Store> {
    let store = |(kind, takes, call): &(Kind, Option<u64>, Option<u64>)| Store {
        kind: *kind,
        takes: *takes,
        call: *call,
    };
    changes.iter().map(store).collect()
}

#[test]
fn the_limit_begins_again_when_a_store_ends() {
    let slow = stores(&[(Place, Some(20_000), None); 4]);
    let kept = kept(&slow, 0, false);
    assert_eq!((kept.stored, kept.ended), (vec![0, 1, 2, 3], Some(80_000)));
}

#[test]
fn a_change_that_waits_goes_to_the_server_that_the_switch_leaves() {
    for kind in KINDS
        .into_iter()
        .filter(|kind| !matches!(kind, HeldRemoval | Switch))
    {
        for quit in [500, 3_000, 45_000] {
            let changes = stores(&[
                (kind, SLOW, Some(0)),
                (kind, FAST, Some(1)),
                (Switch, FAST, Some(200)),
            ]);
            let kept = kept(&changes, quit, false);
            assert_eq!(kept.astray, [0; 0], "{kind:?}, quit at {quit}");
            assert_eq!(kept.stored.len(), 3, "{kind:?}, quit at {quit}");
        }
    }
}

#[test]
fn the_end_keeps_the_order_of_two_switches() {
    for kind in KINDS.into_iter().filter(|kind| *kind != Switch) {
        let changes = stores(&[
            (Switch, SLOW, None),
            (kind, SLOW, None),
            (Switch, FAST, None),
        ]);
        let changes = match kind {
            HeldRemoval => vec![changes[0], changes[2], changes[1]],
            _ => changes,
        };
        let stored = kept(&changes, 0, false).stored;
        let switches = stored.iter().filter(|at| changes[**at].kind == Switch);
        assert!(
            switches.clone().count() == 2 && switches.is_sorted(),
            "{kind:?}: the changes ended in the order {stored:?}"
        );
    }
}

#[test]
fn a_choice_of_a_server_waits_for_no_change() {
    let changes = stores(&[(Rating, SLOW, Some(0)), (Switch, FAST, Some(1_000))]);
    for quit in [2, 45_000] {
        assert_eq!(kept(&changes, quit, false).stored, [1, 0]);
    }
}

/// Another computer can accept a request while the app only looks at it.
#[test]
fn a_change_that_waits_keeps_its_server_without_a_choice_of_the_user() {
    let stores = OpenStores::default();
    let mut list = stores.0.list.lock();
    for _ in 0..2 {
        list.push(Touched::speech(), AtEnd::InTurn, Box::new(|_| {}));
    }
    let after =
        |switches| -> Option<Arc<dyn ChosenServer>> { Some(Arc::new(AfterSwitches(switches))) };
    let now = Instant::now();
    assert_eq!(list.next(0, RunBy::Call, now, after(0).as_ref()), Ok(0));
    list.begin(0, RunBy::Call, now).unwrap();
    assert!(list.next(1, RunBy::Call, now, after(0).as_ref()).is_err());
    list.end(0, now);
    assert_eq!(list.next(0, RunBy::Call, now, after(1).as_ref()), Ok(0));
    assert_eq!(called(list.begin(0, RunBy::Call, now).unwrap()), Some(0));
}

#[test]
fn a_change_after_a_shown_switch_does_not_go_to_the_server_of_that_switch() {
    let stores = OpenStores::default();
    let mut list = stores.0.list.lock();
    let after =
        |switches| -> Option<Arc<dyn ChosenServer>> { Some(Arc::new(AfterSwitches(switches))) };
    let now = Instant::now();
    list.push(Touched::default(), AtEnd::Switch, Box::new(|_| {}));
    assert_eq!(list.next(0, RunBy::Call, now, after(0).as_ref()), Ok(0));
    list.begin(0, RunBy::Call, now).unwrap();
    list.end(0, now);
    list.show_switch(after(1));

    list.push(Touched::speech(), AtEnd::InTurn, Box::new(|_| {}));
    list.push(Touched::default(), AtEnd::Switch, Box::new(|_| {}));
    assert_eq!(list.next(1, RunBy::Call, now, after(2).as_ref()), Ok(1));
    list.begin(1, RunBy::Call, now).unwrap();
    assert_eq!(list.next(0, RunBy::Call, now, after(3).as_ref()), Ok(0));
    assert_eq!(called(list.begin(0, RunBy::Call, now).unwrap()), Some(2));
}

struct Quiet;

impl ryn_api::PartialBackend for Quiet {}

#[test]
fn a_store_of_the_details_of_a_book_is_a_write_of_them_from_its_click_until_its_end() {
    let library = LibraryId("home".into());
    let book = BookId(1);
    let picks = [FieldPick {
        book,
        field: DetailField::Isbn,
    }];
    let fixes = [FixChange {
        book,
        title: String::new(),
        field: FixField::Title,
        before: String::new(),
        after: String::new(),
        authors: Vec::new(),
        series: None,
    }];
    for (what, touched, writes_details) in [
        ("a cover", Touched::covers(&library, &[book]), true),
        (
            "found details",
            Touched::found_details(&library, &picks),
            true,
        ),
        ("a fix", Touched::fixes(&library, &fixes), true),
        ("a voice", Touched::voice(&library, book), true),
        ("a merge", Touched::whole_books(&library, [book]), true),
        ("a bookmark", Touched::mark(&library, book), false),
    ] {
        for is_dropped in [true, false] {
            let stores = OpenStores::default();
            let writes = stores.detail_writes();
            let store = stores.begin_change_without_limit(touched.clone(), |_| ());
            assert_eq!(writes.runs(book), writes_details, "{what}");
            assert!(!writes.runs(BookId(2)), "{what}");
            if is_dropped {
                store.drop_if_not_begun();
            } else {
                store.run(&Quiet);
            }
            assert!(!writes.runs(book), "{what}, dropped: {is_dropped}");
        }
    }
}

fn check_quit(stores: &[Store], quit: u64) {
    let end = kept(stores, quit, false);
    for has_limit in [true, false] {
        let after = kept_by(Some(has_limit), stores, quit, false);
        let text = || format!("{stores:?}, quit at {quit}: end {end:?}, {has_limit} {after:?}");
        let hangs = |store: &Store| store.takes.is_none();
        // Without a limit, a quit can wait without an end for a store that hangs (#12).
        if has_limit || !stores.iter().any(hangs) {
            assert!(after.ended.is_some() || end.ended.is_none(), "{}", text());
        }
        if has_limit && let Some(end) = end.ended {
            assert!(after.ended.is_some_and(|ended| ended <= end), "{}", text());
        }
        for lost in end.stored.iter().filter(|at| !after.stored.contains(at)) {
            let mut newer = after.stored.iter().filter(|newer| *newer > lost);
            let is_written = newer.any(|one| stores[*one].writes_each_value_of(&stores[*lost]));
            assert!(
                after.ended.is_none() || is_written,
                "lost {lost}: {}",
                text()
            );
        }
    }
}

const AWAITED: [Kind; 7] = [
    Mark,
    ReaderColour(1),
    ReaderDelete(1),
    Colour(1),
    Voice,
    Words(&[1, 2]),
    Words(&[1]),
];

const CASES: usize = AWAITED.len() * TIMES;

fn check_quit_of<const COUNT: usize>(number: usize, quit: u64) {
    let stores: [Store; COUNT] = std::array::from_fn(|place| {
        let number = number / CASES.pow(place as u32);
        let kind = AWAITED[number % AWAITED.len()];
        timed(kind, number / AWAITED.len() % TIMES)
    });
    check_quit(&case(&stores).unwrap(), quit);
}

#[test]
fn a_quit_that_waits_keeps_what_the_end_of_the_app_keeps_and_ends_if_it_ends() {
    for number in 0..CASES.pow(2) {
        check_quit_of::<2>(number, 2_000);
    }
}

#[test]
fn a_quit_that_waits_for_three_changes_keeps_what_the_end_of_the_app_keeps() {
    for number in (0..CASES.pow(3)).step_by(211) {
        check_quit_of::<3>(number, QUITS[number % QUITS.len()]);
    }
}

#[test]
fn the_end_waits_for_a_store_that_the_quit_passed_only_if_it_begins_after_it() {
    let of = OpenStores::default();
    let mut list = of.0.list.lock();
    let start = Instant::now();
    let at = |time| start + Duration::from_millis(time);
    let has_limit = true;
    let awaited = [Touched::speech(), Touched::fonts()].map(|touched| Awaited {
        store: StoreAtEnd {
            id: list.push(touched, AtEnd::Beside { has_limit }, Box::new(|_| {})),
            stores: of.clone(),
        },
        has_limit,
    });
    list.begin(0, RunBy::Call, start).unwrap();
    list.last_end = Some(start);
    assert!(!list.quit_looks(&awaited, at(LIMIT - 1)).goes_on);
    assert!(list.quit_looks(&awaited, at(LIMIT)).goes_on);

    list.last_end = Some(at(LIMIT));
    list.begin(1, RunBy::End, at(LIMIT)).unwrap();
    assert!(list.app_ends_at(at(LIMIT)) >= Some(at(2 * LIMIT)));
    list.end(1, at(LIMIT + 100));
    let now = at(LIMIT + 100);
    assert_eq!(list.app_ends_at(now), Some(now));
}

#[test]
fn a_quit_that_waits_hears_of_each_start_end_and_drop_of_a_store() {
    let stores = OpenStores::default();
    let (tell, told) = std::sync::mpsc::channel();
    let stored = stores.begin(|_| ());
    let dropped = stores.begin(|_| ());
    stores.begin_quit(move || tell.send(()).unwrap());
    stored.run(&Quiet);
    assert_eq!(told.try_iter().count(), 2);
    dropped.drop_if_not_begun();
    assert_eq!(told.try_iter().count(), 1);
}

const STUDY: Option<&str> = Some("study");
const OFFICE: Option<&str> = Some("office");

fn server(computer: Option<&'static str>) -> Arc<dyn ChosenServer> {
    Arc::new(OfComputer(computer))
}

struct OfComputer(Option<&'static str>);

impl ChosenServer for OfComputer {
    fn run(&self, work: Box<dyn FnOnce() + '_>) {
        work();
    }

    fn computer(&self) -> Option<String> {
        self.0.map(str::to_owned)
    }
}

const NO_LIMIT: AtEnd = AtEnd::Beside { has_limit: false };

/// The store of each change gets its server. Only the first one runs.
fn begin_at(changes: [(Option<&'static str>, Touched); 2], now: Instant) -> OpenStores {
    let stores = OpenStores::default();
    let mut list = stores.0.list.lock();
    for (at, (computer, touched)) in changes.into_iter().enumerate() {
        list.push(touched, NO_LIMIT, Box::new(|_| {}));
        let _ = list.next(at, RunBy::Call, now, Some(&server(computer)));
        if at == 0 {
            list.begin(0, RunBy::Call, now).unwrap();
        }
    }
    drop(list);
    stores
}

fn waits(stores: &OpenStores, now: Instant) -> bool {
    let list = stores.0.list.lock();
    list.starts_at(1, RunBy::Call, now) != Some(now)
}

/// Changes that the computer with the library stores.
fn changes_of_a_copy() -> Vec<(&'static str, Touched)> {
    let library = LibraryId("home".into());
    let book = BookId(1);
    let target = BookTarget {
        library: library.clone(),
        book,
    };
    let note = HighlightChange::note(Some("a note".into()));
    let rating = vec![BookField::Rating];
    vec![
        ("a cover", Touched::covers(&library, &[book])),
        ("a voice", Touched::voice(&library, book)),
        ("a rating", Touched::fields(&library, [book], rating)),
        ("a note", Touched::highlight_edit(&target, "one", &note)),
        ("a word", Touched::words(&["quay".into()])),
        ("the name of an e-reader", Touched::device_name("kobo")),
        ("a service", Touched::service("goodreads")),
        ("the fields of the check", Touched::health_fields()),
    ]
}

/// The quit does not go on, and the app does not end, before the first change is stored.
fn is_awaited_after_the_newer_one(stores: &OpenStores, now: Instant) -> bool {
    let first = Awaited {
        store: stores.at_end(0),
        has_limit: false,
    };
    let mut list = stores.0.list.lock();
    list.begin(1, RunBy::Call, now).unwrap();
    list.end(1, now);
    !list.quit_looks(&[first], now).goes_on && list.app_ends_at(now).is_none()
}

#[test]
fn a_quit_waits_for_a_change_of_one_computer_after_another_computer_stored_the_same_kind() {
    let now = Instant::now();
    // The computer with the library has the name of the e-reader, and this one has its options.
    let forgets = ("an e-reader to forget", Touched::forgotten_device("kobo"));
    for (what, touched) in changes_of_a_copy().into_iter().chain([forgets]) {
        for second in [OFFICE, None] {
            let stores = begin_at([(STUDY, touched.clone()), (second, touched.clone())], now);
            assert!(
                is_awaited_after_the_newer_one(&stores, now),
                "the quit goes on before the first computer stored {what}, second: {second:?}"
            );
        }
        let stores = begin_at([(STUDY, touched.clone()), (STUDY, touched)], now);
        assert!(
            !is_awaited_after_the_newer_one(&stores, now),
            "the quit waits for {what}, and a newer one is stored in its place"
        );
    }
}

#[test]
fn a_change_waits_for_an_older_one_unless_it_goes_to_another_computer() {
    let now = Instant::now();
    for (what, touched) in changes_of_a_copy() {
        for (first, second, is_held) in [
            (STUDY, OFFICE, false),
            (STUDY, STUDY, true),
            (STUDY, None, true),
            (None, STUDY, true),
            (None, None, true),
        ] {
            let stores = begin_at([(first, touched.clone()), (second, touched.clone())], now);
            assert_eq!(
                waits(&stores, now),
                is_held,
                "{what} of {second:?} after one of {first:?}"
            );
        }
    }
}

#[test]
fn a_change_waits_for_an_older_one_that_this_computer_keeps_for_each_computer() {
    let library = LibraryId("home".into());
    let kobo = || Touched::device_options(Some("kobo"));
    let now = Instant::now();
    for (what, older, newer) in [
        ("a font", Touched::fonts(), Touched::fonts()),
        ("the language", Touched::language(), Touched::language()),
        ("the options of an e-reader", kobo(), kobo()),
        (
            "an e-reader that the user forgets",
            kobo(),
            Touched::forgotten_device("kobo"),
        ),
        (
            "a removal of a book with an audiobook",
            Touched::audiobook(&library, BookId(1)),
            Touched::whole_books(&library, [BookId(1)]),
        ),
    ] {
        let stores = begin_at([(STUDY, older), (OFFICE, newer)], now);
        assert!(waits(&stores, now), "{what} does not wait");
    }
}
