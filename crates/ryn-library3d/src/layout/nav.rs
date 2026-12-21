//! The shelf navigation (`docs/library/3d.md`, "Shelf navigation"): the moves of the keys
//! from book to book on a shelf, from shelf to shelf, from bay to bay along a row, and
//! from place to place; where a book stands, in words that a front end can say; the book
//! in front of the camera; the side that a sound cue comes from; and the move of the
//! camera to a book.
//!
//! A shelf is one shelf of one bay. A row is the bays of one place (a run of the gallery
//! library or a room of the grand hall) in walking order, which is from the left to the
//! right seen from the front. In the nook and the home library the whole room is the
//! place, and the upper tier of the home library is a row of its own.

use super::*;
use crate::movement::Glide;

/// A key of the shelf navigation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Move {
    /// ←: the book to the left: the previous book on the shelf, else the last book of the
    /// bay to the left in the row, on its shelf nearest in height. At the end of the row,
    /// the move stops.
    Left,
    /// →: the book to the right: the next book on the shelf, else the first book of the bay
    /// to the right in the row, on its shelf nearest in height. At the end of the row, the
    /// move stops.
    Right,
    /// ↑: the shelf above in the same bay, to the book nearest along the shelf. In the home
    /// library, from the top shelf of a bay to the lowest shelf of the column of the upper
    /// tier above it. At the top, the move stops.
    Up,
    /// ↓: the shelf below in the same bay, to the book nearest along the shelf; from the
    /// upper tier of the home library back to the bay under it. At the bottom, the move
    /// stops.
    Down,
    /// Page Up: the first book of the place before, in the shelf order. Places without
    /// books (the reading rooms) are skipped. In the nook and the home library, the move
    /// stops: the library has one room.
    PreviousPlace,
    /// Page Down: the first book of the place after, as [`Move::PreviousPlace`].
    NextPlace,
}

/// What a move met. A move that meets [`Edge::RowEnd`], [`Edge::Top`], [`Edge::Bottom`],
/// [`Edge::FirstPlace`], [`Edge::LastPlace`], or [`Edge::OneRoom`] stays at its book.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edge {
    /// The move went past the end of a shelf into the next bay of the row.
    Crossed,
    /// The row ends on this side: the end of the run or of the room.
    RowEnd,
    Top,
    Bottom,
    /// The move went into another place: a run of the gallery library or a room of the
    /// grand hall.
    Door,
    FirstPlace,
    LastPlace,
    /// The library has one room: the nook and the home library.
    OneRoom,
}

/// The result of a move.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Moved {
    /// The book after the move: the same book if the move met the end of something.
    pub slot: usize,
    pub edge: Option<Edge>,
    /// Where the thing that the move met stands: the end of the shelf, the middle of the
    /// new place, or the book. A sound cue comes from there.
    pub at: Vec3,
}

/// The name of a bay: its letter in its place, from the left ("A" for 0).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BayName {
    pub index: usize,
    /// A column of the upper tier of the home library.
    pub upper: bool,
}

/// Where a book stands, for the words of the place.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Location {
    /// The genre of the section.
    pub section: Genre,
    /// The sections are genre families: the nook and the home library.
    pub families: bool,
    /// The run or the room, with its number. `None` in the nook and the home library.
    pub place: Option<(PlaceKind, usize)>,
    /// `None` in the nook, which has one bay.
    pub bay: Option<BayName>,
    /// The shelf, from 1 at the top of the bay.
    pub shelf: usize,
    /// The book on its shelf, from 1 at the left.
    pub book: usize,
    /// The books on the shelf.
    pub of: usize,
}

/// The move of the camera to a book.
#[derive(Debug, Clone)]
pub enum Step {
    /// Without motion: the camera is at once at the pose.
    Cut(Pose),
    Move(Transition),
}

/// The farthest move that eases straight to the next view, with no route: 2.5 m, on the
/// same floor, if the straight way is clear (`Glide::ease`). With Reduce Motion the camera
/// cuts there. A farther move glides along the route of `route_to_book`, or fades.
const EASE_REACH: f64 = 2.5;

/// The side of `point` seen from `pose`, for the pan of a sound cue: -1 at the left, 0 in
/// front or behind, 1 at the right. Only the direction on the floor counts.
pub fn pan(pose: &Pose, point: Vec3) -> f64 {
    let d = point - pose.eye;
    let flat = d.flat_length();
    if flat < 1e-9 {
        return 0.0;
    }
    let right = Vec3::new(pose.yaw.cos(), 0.0, -pose.yaw.sin());
    ((d.x * right.x + d.z * right.z) / flat).clamp(-1.0, 1.0)
}

/// The row of a bay: the upper tier of the home library is a row of its own.
fn row_kind(role: BayRole) -> u8 {
    u8::from(matches!(role, BayRole::HomeUpper(_)))
}

impl Library3d {
    /// The books of shelf `shelf` of bay `bay`, from the left.
    fn shelf_row(&self, bay: usize, shelf: usize) -> Vec<usize> {
        let mut row: Vec<usize> = self.bays[bay]
            .books
            .clone()
            .filter(|&p| self.books[p].bay == bay && self.books[p].shelf == shelf)
            .collect();
        row.sort_by(|a, b| self.books[*a].x.total_cmp(&self.books[*b].x));
        row
    }

    /// The shelves of a bay that hold books, from the lowest.
    fn filled_shelves(&self, bay: usize) -> Vec<usize> {
        let mut shelves: Vec<usize> = self.bays[bay]
            .books
            .clone()
            .filter(|&p| self.books[p].bay == bay)
            .map(|p| self.books[p].shelf)
            .collect();
        shelves.sort_unstable();
        shelves.dedup();
        shelves
    }

    /// The bays with books of the row of `bay`, in walking order.
    fn row_bays(&self, bay: usize) -> Vec<usize> {
        let this = &self.bays[bay];
        let mut bays: Vec<usize> = match this.place.and_then(|p| self.places.get(p)) {
            Some(place) => place.bays.clone().collect(),
            None => (0..self.bays.len())
                .filter(|&b| self.bays[b].place.is_none())
                .collect(),
        };
        bays.retain(|&b| {
            !self.bays[b].books.is_empty() && row_kind(self.bays[b].role) == row_kind(this.role)
        });
        let order = |b: usize| match self.bays[b].role {
            BayRole::Home(n) | BayRole::HomeUpper(n) => n,
            _ => b,
        };
        bays.sort_by_key(|&b| order(b));
        bays
    }

    /// The world height of a shelf.
    fn shelf_height(&self, bay: usize, shelf: usize) -> f64 {
        let b = &self.bays[bay];
        b.origin.y + b.shelves[shelf].y
    }

    /// The book of shelf `shelf` of bay `bay` nearest to the bay-local `x`.
    fn nearest_on(&self, bay: usize, shelf: usize, x: f64) -> Option<usize> {
        self.shelf_row(bay, shelf).into_iter().min_by(|a, b| {
            (self.books[*a].x - x)
                .abs()
                .total_cmp(&(self.books[*b].x - x).abs())
        })
    }

    /// The first book of a place in the shelf order.
    fn first_of_place(&self, place: usize) -> Option<usize> {
        self.places
            .get(place)?
            .bays
            .clone()
            .filter(|&b| !self.bays[b].books.is_empty())
            .flat_map(|b| self.bays[b].books.clone())
            .filter(|&p| self.bays[self.books[p].bay].place == Some(place))
            .min()
    }

    /// The move of a key from the book at `slot` (a position in the shelf order).
    pub fn nav(&self, slot: usize, step: Move) -> Moved {
        let book = &self.books[slot];
        let (bay, shelf, x) = (book.bay, book.shelf, book.x);
        let stay = |edge: Edge, at: Vec3| Moved {
            slot,
            edge: Some(edge),
            at,
        };
        let go = |to: usize, edge: Option<Edge>, at: Vec3| Moved { slot: to, edge, at };
        match step {
            Move::Left | Move::Right => {
                let right = step == Move::Right;
                let row = self.shelf_row(bay, shelf);
                let at = row.iter().position(|&p| p == slot).unwrap_or(0);
                let next = if right {
                    row.get(at + 1)
                } else {
                    at.checked_sub(1).and_then(|i| row.get(i))
                };
                if let Some(&next) = next {
                    return go(next, None, self.book_centre(next));
                }
                let y = self.bays[bay].shelves[shelf].y;
                let end = self.bays[bay].point(if right { BAY_WIDTH } else { 0.0 }, y, 0.0);
                let bays = self.row_bays(bay);
                let k = bays.iter().position(|&b| b == bay).unwrap_or(0);
                let beside = if right {
                    bays.get(k + 1)
                } else {
                    k.checked_sub(1).and_then(|i| bays.get(i))
                };
                let Some(&beside) = beside else {
                    return stay(Edge::RowEnd, end);
                };
                // The shelf of the next bay nearest in height, and its first or last book.
                let height = self.shelf_height(bay, shelf);
                let target = self.filled_shelves(beside).into_iter().min_by(|a, b| {
                    (self.shelf_height(beside, *a) - height)
                        .abs()
                        .total_cmp(&(self.shelf_height(beside, *b) - height).abs())
                });
                let row = target
                    .map(|s| self.shelf_row(beside, s))
                    .unwrap_or_default();
                let next = if right { row.first() } else { row.last() };
                match next {
                    Some(&next) => go(next, Some(Edge::Crossed), end),
                    None => stay(Edge::RowEnd, end),
                }
            }
            Move::Up | Move::Down => {
                let up = step == Move::Up;
                let shelves = self.filled_shelves(bay);
                let next = if up {
                    shelves.iter().find(|&&s| s > shelf).copied()
                } else {
                    shelves.iter().rev().find(|&&s| s < shelf).copied()
                };
                if let Some(next) = next.and_then(|s| self.nearest_on(bay, s, x)) {
                    return go(next, None, self.book_centre(next));
                }
                // The upper tier of the home library stands above its bay of the wall.
                let stacked = match self.bays[bay].role {
                    BayRole::Home(n) if up => Some(BayRole::HomeUpper(n)),
                    BayRole::HomeUpper(n) if !up => Some(BayRole::Home(n)),
                    _ => None,
                };
                let other = stacked.and_then(|role| {
                    let b = self
                        .bays
                        .iter()
                        .position(|b| b.role == role && !b.books.is_empty())?;
                    let shelves = self.filled_shelves(b);
                    let s = if up { shelves.first() } else { shelves.last() };
                    self.nearest_on(b, *s?, x)
                });
                match other {
                    Some(next) => go(next, None, self.book_centre(next)),
                    None => stay(
                        if up { Edge::Top } else { Edge::Bottom },
                        self.book_centre(slot),
                    ),
                }
            }
            Move::PreviousPlace | Move::NextPlace => {
                let here = self.book_centre(slot);
                let Some(place) = self.bays[bay].place else {
                    return stay(Edge::OneRoom, here);
                };
                let next = if step == Move::NextPlace {
                    (place + 1..self.places.len()).find_map(|p| self.first_of_place(p))
                } else {
                    (0..place).rev().find_map(|p| self.first_of_place(p))
                };
                match next {
                    Some(next) => {
                        let p = self.bays[self.books[next].bay].place.unwrap_or(place);
                        go(next, Some(Edge::Door), self.places[p].centre)
                    }
                    None if step == Move::NextPlace => stay(Edge::LastPlace, here),
                    None => stay(Edge::FirstPlace, here),
                }
            }
        }
    }

    /// Where the book at `slot` stands. A slot without a book (in a library of 0 books)
    /// stands nowhere: no place, no bay, and 0 for the shelf, the book, and the count.
    pub fn location(&self, slot: usize) -> Location {
        let families = matches!(self.tier, Tier::Nook | Tier::Home);
        let Some(b) = self.books.get(slot) else {
            return Location {
                section: Genre::Other,
                families,
                place: None,
                bay: None,
                shelf: 0,
                book: 0,
                of: 0,
            };
        };
        let bay = &self.bays[b.bay];
        let place = bay.place.and_then(|p| self.places.get(p).map(|pl| (p, pl)));
        let name = match (bay.role, place) {
            (BayRole::Nook, _) => None,
            (BayRole::Home(n), _) => Some(BayName {
                index: n,
                upper: false,
            }),
            (BayRole::HomeUpper(n), _) => Some(BayName {
                index: n,
                upper: true,
            }),
            (_, Some((_, pl))) => Some(BayName {
                index: b.bay.saturating_sub(pl.bays.start),
                upper: false,
            }),
            (_, None) => None,
        };
        let row = self.shelf_row(b.bay, b.shelf);
        Location {
            section: b.genre,
            families,
            place: place.map(|(_, pl)| (pl.kind, pl.number)),
            bay: name,
            shelf: bay.shelves.len() - b.shelf,
            book: row.iter().position(|&p| p == slot).map_or(1, |i| i + 1),
            of: row.len(),
        }
    }

    /// The book in front of the camera: the book in the middle of the view within 4 m,
    /// else a book of the nearest bay on the floor of the camera, on the shelf near the
    /// height of the eye and nearest to the camera along the shelf.
    pub fn book_in_front(&self, pose: &Pose) -> Option<usize> {
        if let Some(Hit {
            pick: Pick::Book(slot),
            ..
        }) = self.pick(pose.eye, pose.direction(), 4.0)
        {
            return Some(slot);
        }
        let floor_y = pose.eye.y - EYE;
        let ahead = pose.direction();
        let bay = (0..self.bays.len())
            .filter(|&b| {
                let bay = &self.bays[b];
                !bay.books.is_empty() && (bay.origin.y - floor_y).abs() < 1.0
            })
            .map(|b| {
                let front = self.bays[b].point(BAY_WIDTH / 2.0, 0.0, 0.0);
                let d = Vec3::new(front.x - pose.eye.x, 0.0, front.z - pose.eye.z);
                let behind = if d.x * ahead.x + d.z * ahead.z < 0.0 {
                    3.0
                } else {
                    0.0
                };
                (d.flat_length() + behind, b)
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, b)| b)
            .or_else(|| (0..self.bays.len()).find(|&b| !self.bays[b].books.is_empty()))?;
        let b = &self.bays[bay];
        let eye_y = pose.eye.y - b.origin.y - 0.45;
        let shelf = self.filled_shelves(bay).into_iter().min_by(|s, t| {
            (b.shelves[*s].y - eye_y)
                .abs()
                .total_cmp(&(b.shelves[*t].y - eye_y).abs())
        })?;
        let x = (pose.eye - b.origin).dot(b.right);
        self.nearest_on(bay, shelf, x)
    }

    /// The move of the camera from `from` to the view of the book at `slot`. A near view
    /// with a clear way eases there (or cuts with `reduce_motion`); a far one glides along
    /// the route of [`Library3d::route_to_book`] (or fades).
    pub fn step_to_book(&self, from: Pose, slot: usize, reduce_motion: bool) -> Step {
        let view = self.view_of_book(slot);
        let near = (view.eye - from.eye).flat_length() <= EASE_REACH
            && (view.eye.y - from.eye.y).abs() < 0.3
            && path::leg_clear(&self.world, from.eye, view.eye, view.eye.y - EYE, 0.0);
        if near {
            if reduce_motion {
                Step::Cut(view)
            } else {
                Step::Move(Transition::Glide(Glide::ease(from, view)))
            }
        } else {
            Step::Move(
                self.route_to_book(from.eye, slot)
                    .transition(from, reduce_motion),
            )
        }
    }
}

#[cfg(test)]
#[path = "nav_tests.rs"]
mod tests;
