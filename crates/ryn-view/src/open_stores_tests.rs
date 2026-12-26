//! The end of the app against a model of the end before the changes had an order.

use ryn_api::{BookId, LibraryId};

use super::*;

const LIMIT: u64 = 30_000;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Kind {
    Place,
    Bookmark,
    ReaderMark,
    Colour(u8),
    Speed,
    Status,
    Rating,
    Merge,
    HeldRemoval,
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
        match self.kind {
            Place => Touched::default(),
            Bookmark => Touched::bookmark(&library, BookId(1)),
            ReaderMark => Touched::highlight_in_reader(&library, BookId(1)),
            Colour(id) => {
                let (library, book) = (library.clone(), BookId(1));
                Touched::highlight(&BookTarget { library, book }, &id.to_string())
            }
            Speed => Touched::listen_speed(),
            Status => field(BookField::Status),
            Rating => field(BookField::Rating),
            Merge | HeldRemoval => Touched::whole_books(&library, [BookId(1)]),
        }
    }

    fn at_end(&self) -> AtEnd {
        match self.kind {
            Place | Bookmark | ReaderMark => AtEnd::InTurn,
            Speed | Status => AtEnd::Beside { has_limit: true },
            Colour(_) | Rating | Merge => AtEnd::Beside { has_limit: false },
            HeldRemoval => AtEnd::Last,
        }
    }

    fn may_write_the_value_of(&self, other: &Store) -> bool {
        let is_one_mark = matches!((self.kind, other.kind), (ReaderMark, ReaderMark));
        !is_one_mark
            && self.touched().touches(&other.touched())
            && self.touched().is_one_value()
            && other.touched().is_one_value()
    }
}

/// The stores in the order of their ends, and the time when the app ended.
#[derive(Debug, Default, PartialEq)]
struct Kept {
    stored: Vec<usize>,
    ended: Option<u64>,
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
    };
    let is_held = |store: &&Store| store.at_end() == AtEnd::Last;
    for store in stores.iter().filter(|store| !is_held(store)) {
        push(&mut list, store);
    }
    let count = stores.len();
    let mut kept = Kept::default();
    let mut busy: Vec<Busy> = Vec::new();
    let mut now = 0;
    loop {
        while let Some(one) = busy.iter().position(|busy| busy.until == Some(now)) {
            let ended = busy.remove(one).store;
            list.end(ended as u64, at(now));
            kept.stored.push(ended);
        }
        if now == quit {
            list.last_end = Some(at(now));
            for store in stores.iter().filter(is_held) {
                push(&mut list, store);
            }
        }
        let is_over = |list: &List| {
            let ends = list.app_ends_at(at(now));
            now >= quit && ends.is_some_and(|ends| ends <= at(now))
        };
        if is_over(&list) {
            kept.ended = Some(now);
            return kept;
        }
        let mut wakes = vec![(now < quit).then_some(quit)];
        let mut actors: Vec<usize> = (0..2 * count).collect();
        actors.rotate_left(if ends_first { count } else { 0 });
        let mut goes_on = true;
        while std::mem::take(&mut goes_on) {
            for &actor in &actors {
                let store = actor % count;
                let (by, begins) = if actor < count {
                    (RunBy::Call, stores[store].call)
                } else {
                    (RunBy::End, Some(quit))
                };
                wakes.push(begins);
                let is_busy = busy.iter().any(|busy| busy.actor == actor);
                if is_busy || begins.is_none_or(|begins| begins > now) {
                    continue;
                }
                let Some(position) = list.position(store as u64) else {
                    continue;
                };
                match list.next(position, by, at(now)) {
                    Err(until) => wakes.push(until.map(time)),
                    Ok(next) => {
                        let (id, _) = list.begin(next, by, at(now)).unwrap();
                        let store = id as usize;
                        let until = stores[store].takes.map(|takes| now + takes);
                        busy.push(Busy {
                            actor,
                            store,
                            until,
                        });
                        goes_on = true;
                    }
                }
            }
        }
        if is_over(&list) {
            kept.ended = Some(now);
            return kept;
        }
        wakes.extend(busy.iter().map(|busy| busy.until));
        if now >= quit {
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
    matches!(store.kind, Place | Bookmark | ReaderMark | Status | Rating)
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

const KINDS: [Kind; 10] = [
    Place,
    Bookmark,
    ReaderMark,
    Colour(1),
    Colour(2),
    Speed,
    Status,
    Rating,
    Merge,
    HeldRemoval,
];

const FAST: Option<u64> = Some(100);
const SLOW: Option<u64> = Some(7_000);
const OVER_THE_LIMIT: Option<u64> = Some(40_000);
const NEVER: Option<u64> = None;

const QUITS: [u64; 3] = [0, 10_500, 45_000];

fn each_store(each_takes: &[Option<u64>]) -> Vec<Store> {
    let mut each = Vec::new();
    for (kind, takes) in KINDS
        .iter()
        .flat_map(|kind| each_takes.iter().map(move |t| (*kind, *t)))
    {
        for call in [Some(0), Some(1_000), None] {
            if kind != HeldRemoval || call.is_none() {
                each.push(Store { kind, takes, call });
            }
        }
    }
    each
}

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
        for store in &before.stored {
            assert!(after.stored.contains(store), "lost {store}: {}", text());
        }
        let at = |kept: &Kept, store| kept.stored.iter().position(|one| *one == store);
        for newer in 0..stores.len() {
            for older in 0..newer {
                let keeps_newer = at(&before, newer) > at(&before, older);
                let is_older_last = at(&after, older) > at(&after, newer);
                let is_one = stores[newer].may_write_the_value_of(&stores[older]);
                assert!(!(is_one && keeps_newer && is_older_last), "{}", text());
            }
        }
        let holds_the_end = |store: &Store| {
            let has_limit = matches!(
                store.at_end(),
                AtEnd::Beside { has_limit: true } | AtEnd::InTurn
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

#[test]
fn the_end_keeps_each_of_two_changes_that_it_kept_before_and_their_order() {
    let each = each_store(&[FAST, SLOW, OVER_THE_LIMIT, NEVER]);
    for (older, newer) in each
        .iter()
        .flat_map(|older| each.iter().map(move |newer| (older, newer)))
    {
        // The older mark can be of another highlight, so the end waits for it.
        let is_unknown = older.kind == ReaderMark && matches!(newer.kind, Colour(_));
        if is_unknown && older.takes == OVER_THE_LIMIT {
            continue;
        }
        if let Some(stores) = case(&[*older, *newer]) {
            QUITS.iter().for_each(|quit| check(&stores, *quit));
        }
    }
}

#[test]
fn the_end_keeps_each_of_three_changes_that_it_kept_before_and_their_order() {
    let each = each_store(&[FAST, SLOW, NEVER]);
    let count = each.len();
    // Each run of the test takes the same part of all cases.
    for number in (0..count.pow(3)).step_by(37) {
        let of = |place: u32| each[number / count.pow(place) % count];
        if let Some(stores) = case(&[of(2), of(1), of(0)]) {
            check(&stores, QUITS[number % QUITS.len()]);
        }
    }
}

#[test]
fn many_changes_that_hang_add_no_limit_each_to_the_end() {
    for kind in [Speed, ReaderMark, Place] {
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
        assert!(ends(20) < 71_000, "{kind:?}: {}", ends(20));
    }
}
