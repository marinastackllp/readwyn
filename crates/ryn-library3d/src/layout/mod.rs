mod bay;
mod draft;
pub mod gallery;
pub mod hall;
pub mod home;
pub mod nav;
pub mod nook;
mod path;
pub mod reading;
mod rooms;
pub mod scene;
mod shelves;

use std::ops::Range;

use ryn_api::{Genre, Library3dBook, ReadingStatus};

use crate::movement::{EYE, Pose, Transition, Vec3, World};
use crate::order::{Shelved, shelf_order};
use crate::physical::{BookSize, book_size, shelf_jitter};
use crate::signs::{self, Directory};
use crate::tier::Tier;

pub use bay::{
    BACK, BAY_DEPTH, BAY_HEIGHT, BAY_SHELVES, BAY_WIDTH, BOARD, Bay, BayRole, PLINTH, SHELF_PITCH,
    SIDE, Shelf, shelf_y,
};
pub use gallery::Obstacle;
pub use nav::{BayName, Edge, Location, Move, Moved, Step, pan};
pub use nook::NOOK_SHELVES;
pub use reading::{READ_REACH, ReadRoute, ReadingPlace, Surface};
pub use scene::{
    Architecture, Door, Flight, Furniture, FurnitureKind, Lamp, LampKind, Material, ObjectKind,
    ObjectSlot, Opening, OpeningKind, Part, Railing, Room, RoomKind, Seats, Slab, Spot, Sun, View,
    Wall, Window, facing_right, facing_vector,
};
pub use shelves::BOOKEND;

use draft::{Draft, Shape};
use shelves::Item;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Marker {
    None,
    /// `length` only carries the progress: the shader hangs the ribbon 1.2 cm plus 4.5 cm times the
    /// progress (`marker_box`).
    Ribbon {
        length: f64,
    },
    Slip {
        accent: bool,
    },
}

pub fn ribbon_length(progress: f64) -> f64 {
    0.012 + 0.17 * progress.clamp(0.0, 1.0)
}

pub fn marker_of(book: &Library3dBook) -> Marker {
    let progress = f64::from(book.percent_read.unwrap_or(0.0)) / 100.0;
    match book.status {
        Some(ReadingStatus::CurrentlyReading) | Some(ReadingStatus::DidNotFinish) => {
            Marker::Ribbon {
                length: ribbon_length(progress),
            }
        }
        Some(status @ (ReadingStatus::NextUp | ReadingStatus::ToRead)) => Marker::Slip {
            accent: status == ReadingStatus::NextUp,
        },
        _ => Marker::None,
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BookPlacement {
    /// An index into the list that [`Library3d::new`] got.
    pub book: usize,
    pub genre: Genre,
    pub bay: usize,
    pub shelf: usize,
    /// The middle of the book, in bay-local x.
    pub x: f64,
    /// In radians.
    pub lean: f64,
    pub inset: f64,
    pub pull: f64,
    pub size: BookSize,
    pub marker: Marker,
}

/// `right` runs along the thickness, `up` along the spine, and `normal` out of the spine.
/// `size` is (thickness, height, depth) along these axes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BookTransform {
    pub centre: Vec3,
    pub right: Vec3,
    pub up: Vec3,
    pub normal: Vec3,
    pub size: Vec3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LabelKind {
    ShelfEdge,
    AboveBay,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Label {
    pub kind: LabelKind,
    pub text: String,
    pub bay: usize,
    pub shelf: Option<usize>,
    pub position: Vec3,
    pub facing: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bookend {
    pub bay: usize,
    pub shelf: usize,
    /// The foot of its upright, not the middle.
    pub position: Vec3,
    pub facing: f64,
    pub height: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaceKind {
    Run,
    Room,
    ReadingRoom,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Place {
    pub kind: PlaceKind,
    pub floor: usize,
    /// +1 for the left side seen from the entrance (x > 0), -1 for the right side.
    pub side: i8,
    pub number: usize,
    pub bays: Range<usize>,
    pub runs: Vec<signs::Run>,
    pub sign: Vec<String>,
    pub centre: Vec3,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Sign {
    pub place: usize,
    pub lines: Vec<String>,
    pub position: Vec3,
    pub facing: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoardKind {
    Entrance,
    Floor(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoardLineKind {
    Heading,
    Line,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BoardLine {
    pub kind: BoardLineKind,
    pub rooms: String,
    pub text: String,
    pub range: Option<String>,
    pub place: Option<usize>,
    /// [left, top, right, bottom] in metres from the top-left corner of the board.
    pub rect: [f64; 4],
}

#[derive(Debug, Clone, PartialEq)]
pub struct DirectoryBoard {
    pub kind: BoardKind,
    pub title: String,
    pub subtitle: String,
    pub position: Vec3,
    pub facing: f64,
    pub width: f64,
    pub height: f64,
    pub lines: Vec<BoardLine>,
}

/// `waypoints` are at eye height, and the last one is the place to view from.
#[derive(Debug, Clone, PartialEq)]
pub struct Route {
    pub waypoints: Vec<Vec3>,
    pub target: Vec3,
}

impl Route {
    pub fn transition(&self, start: Pose, reduce_motion: bool) -> Transition {
        Transition::new(start, &self.waypoints, self.target, reduce_motion)
    }

    pub fn end(&self) -> Pose {
        Pose::looking_at(*self.waypoints.last().unwrap_or(&self.target), self.target)
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Waypoints {
    /// (inside, outside) of the opening of a room, or the place in front of a run twice.
    pub places: Vec<(Vec3, Vec3)>,
    pub crossings: Vec<Vec3>,
    pub stairs_up: Vec<Vec<Vec3>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pick {
    /// A position in the shelf order.
    Book(usize),
    Sign(usize),
    DirectoryLine {
        board: usize,
        line: usize,
        place: usize,
    },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hit {
    pub pick: Pick,
    pub distance: f64,
}

#[derive(Debug, Clone)]
pub struct Library3d {
    /// Larger than the tier asked for if the books do not fit in that one.
    pub tier: Tier,
    pub order: Vec<Shelved>,
    pub bays: Vec<Bay>,
    /// In shelf order.
    pub books: Vec<BookPlacement>,
    pub labels: Vec<Label>,
    pub bookends: Vec<Bookend>,
    pub places: Vec<Place>,
    pub signs: Vec<Sign>,
    pub boards: Vec<DirectoryBoard>,
    pub directory: Option<Directory>,
    pub objects: Vec<ObjectSlot>,
    pub architecture: Architecture,
    pub world: World,
    pub spawn: Pose,
    pub views: Vec<(&'static str, Pose)>,
    pub bounds: (Vec3, Vec3),
    pub reading_places: Vec<ReadingPlace>,
    occluders: Vec<(Vec3, Vec3)>,
    shape: Shape,
    reach: Option<path::Reach>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AimPoint {
    pub eye: Vec3,
    pub point: Vec3,
    pub log: String,
}

impl Library3d {
    pub fn aim_point(&self, aim: crate::movement::run::Aim) -> Option<AimPoint> {
        use crate::movement::run::{Aim, index_at};
        match aim {
            Aim::Sign(share) if !self.signs.is_empty() => {
                let sign = &self.signs[index_at(share, self.signs.len())];
                Some(AimPoint {
                    eye: sign.position + scene::facing_vector(sign.facing) * 3.0
                        - Vec3::new(0.0, 0.8, 0.0),
                    point: sign.position,
                    // Not UI text: a line of the log of a run.
                    log: format!("the sign of place {}: {:?}", sign.place, sign.lines),
                })
            }
            Aim::Line(share) => {
                let lines: Vec<_> = self
                    .boards
                    .iter()
                    .flat_map(|b| {
                        b.lines
                            .iter()
                            .filter(|l| l.kind == BoardLineKind::Line && l.place.is_some())
                            .map(move |l| (b, l))
                    })
                    .collect();
                (!lines.is_empty()).then(|| {
                    let (board, line) = lines[index_at(share, lines.len())];
                    let (u, w) = (
                        (line.rect[0] + line.rect[2]) / 2.0,
                        (line.rect[1] + line.rect[3]) / 2.0,
                    );
                    let point = board.position
                        + scene::facing_right(board.facing) * (u - board.width / 2.0)
                        + Vec3::new(0.0, board.height / 2.0 - w, 0.0);
                    AimPoint {
                        eye: point + scene::facing_vector(board.facing) * 1.5,
                        point,
                        log: format!(
                            // Not UI text: a line of the log of a run.
                            "the line \"{}\" of the directory \"{}\" (place {:?})",
                            line.text, board.title, line.place
                        ),
                    }
                })
            }
            Aim::Sign(_) => None,
        }
    }

    pub fn new(books: &[Library3dBook], tier: Tier) -> Library3d {
        let order = shelf_order(books);
        let items: Vec<Item> = order
            .iter()
            .map(|s| {
                let book = &books[s.book];
                Item {
                    size: book_size(book, s.genre),
                    jitter: shelf_jitter(book),
                }
            })
            .collect();
        let mut tier = tier;
        loop {
            let mut d = Draft::new(books, &order, &items);
            let fits = match tier {
                Tier::Nook => nook::build(&mut d),
                Tier::Home => home::build(&mut d),
                Tier::Gallery => gallery::build(&mut d),
                Tier::Hall => hall::build(&mut d),
            };
            if fits {
                return Library3d::finish(d, tier, order.clone());
            }
            tier = match tier {
                Tier::Nook => Tier::Home,
                Tier::Home => Tier::Gallery,
                Tier::Gallery | Tier::Hall => Tier::Hall,
            };
        }
    }

    fn finish(d: Draft, tier: Tier, order: Vec<Shelved>) -> Library3d {
        let mut bays = d.bays;
        let books: Vec<BookPlacement> = d
            .placed
            .iter()
            .enumerate()
            .map(|(pos, p)| {
                let s = order[pos];
                let book = &d.books[s.book];
                let jitter = shelf_jitter(book);
                BookPlacement {
                    book: s.book,
                    genre: s.genre,
                    bay: p.shelf.bay,
                    shelf: p.shelf.shelf,
                    x: p.x,
                    lean: p.lean,
                    inset: jitter.inset,
                    pull: jitter.pull,
                    size: d.items[pos].size,
                    marker: marker_of(book),
                }
            })
            .collect();
        for (pos, b) in books.iter().enumerate() {
            let range = &mut bays[b.bay].books;
            if range.start == range.end {
                *range = pos..pos + 1;
            } else {
                range.end = pos + 1;
            }
        }
        let world = World::new(d.solids);
        let reading_places =
            reading::places(&d.arch, &world, matches!(tier, Tier::Nook | Tier::Home));
        let mut objects = d.objects;
        objects.retain(|o| {
            o.spot != Spot::Table
                || !reading_places
                    .iter()
                    .any(|p| p.covers(o.position, o.size.x.max(o.size.z) / 2.0))
        });
        let reach = matches!(d.shape, Shape::Room { .. }).then(|| {
            let feet = d.spawn.eye - Vec3::new(0.0, EYE, 0.0);
            path::Reach::new(&world, feet, 0.0, d.bounds.0, d.bounds.1)
        });
        Library3d {
            tier,
            order,
            bays,
            books,
            labels: d.labels,
            bookends: d.bookends,
            places: d.places,
            signs: d.signs,
            boards: d.boards,
            directory: d.directory,
            objects,
            architecture: d.arch,
            world,
            spawn: d.spawn,
            views: d.views,
            bounds: d.bounds,
            reading_places,
            occluders: d.occluders,
            shape: d.shape,
            reach,
        }
    }

    pub fn floors(&self) -> usize {
        match &self.shape {
            Shape::Hall(h) => h.floors,
            _ => 1,
        }
    }

    pub fn view(&self, name: &str) -> Option<Pose> {
        self.views.iter().find(|(n, _)| *n == name).map(|(_, p)| *p)
    }

    pub fn book_transform(&self, position: usize) -> BookTransform {
        let p = &self.books[position];
        let bay = &self.bays[p.bay];
        let s = p.size;
        let shelf_y = bay.shelves[p.shelf].y;
        let y = shelf_y + s.height / 2.0 * p.lean.cos() + s.thickness / 2.0 * p.lean.sin().abs();
        let z = -p.inset - s.depth / 2.0 + p.pull;
        let (right, up) = (bay.right, bay.up());
        let (c, sn) = (p.lean.cos(), p.lean.sin());
        BookTransform {
            centre: bay.point(p.x, y, z),
            right: right * c + up * sn,
            up: up * c - right * sn,
            normal: bay.normal,
            size: Vec3::new(s.thickness, s.height, s.depth),
        }
    }

    pub fn book_box(&self, position: usize) -> (Vec3, Vec3) {
        let p = &self.books[position];
        let bay = &self.bays[p.bay];
        let t = self.book_transform(position);
        let (r, u, n) = (bay.right, bay.up(), bay.normal);
        let half = |k: fn(&Vec3) -> f64| {
            k(&r).abs() * t.size.x / 2.0
                + k(&u).abs() * t.size.y / 2.0
                + k(&n).abs() * t.size.z / 2.0
        };
        let h = Vec3::new(half(|v| v.x), half(|v| v.y), half(|v| v.z));
        (t.centre - h, t.centre + h)
    }

    pub fn book_centre(&self, position: usize) -> Vec3 {
        let (a, b) = self.book_box(position);
        (a + b) * 0.5
    }

    fn view_point(&self, bay: &Bay, x: f64, distance: f64) -> Vec3 {
        let foot = bay.point(x, 0.0, distance);
        let floor_y = match &self.shape {
            Shape::Hall(_) => bay.origin.y,
            _ => 0.0,
        };
        let free = |p: Vec3| {
            self.world.is_free(p.x, p.z, floor_y)
                && !self.world.is_inside(Vec3::new(p.x, floor_y, p.z))
        };
        let mut eye = Vec3::new(foot.x, floor_y + EYE, foot.z);
        if let Some(reach) = &self.reach {
            for level in [2, 1] {
                let mut best: Option<(f64, Vec3)> = None;
                for step in 0..=10 {
                    for side in -8..=8 {
                        let (out, lateral) = (0.1 * f64::from(step), 0.15 * f64::from(side));
                        let p = bay.point(x + lateral, 0.0, distance + out);
                        let cost = lateral.abs() + out;
                        if reach.level(p) >= level && free(p) && best.is_none_or(|(c, _)| cost < c)
                        {
                            best = Some((cost, p));
                        }
                    }
                }
                if let Some((_, p)) = best {
                    return Vec3::new(p.x, floor_y + EYE, p.z);
                }
            }
        }
        if !free(eye) {
            'search: for step in 1..=12 {
                for lateral in [0.0, -0.3, 0.3, -0.6, 0.6] {
                    let p = bay.point(x + lateral, 0.0, distance + 0.15 * f64::from(step));
                    if free(p) {
                        eye = Vec3::new(p.x, floor_y + EYE, p.z);
                        break 'search;
                    }
                }
            }
        }
        eye
    }

    pub fn view_of_book(&self, position: usize) -> Pose {
        let p = &self.books[position];
        let distance = match &self.shape {
            Shape::Room { view_distance } => *view_distance,
            _ => 1.1,
        };
        let eye = self.view_point(&self.bays[p.bay], p.x, distance);
        Pose::looking_at(eye, self.book_centre(position))
    }

    pub fn route_to_book(&self, from: Vec3, position: usize) -> Route {
        let Some(p) = self.books.get(position) else {
            return Route {
                waypoints: Vec::new(),
                target: from,
            };
        };
        let bay = &self.bays[p.bay];
        let target = self.book_centre(position);
        let view = self.view_of_book(position).eye;
        let mut route = match &self.shape {
            Shape::Room { .. } => Route {
                waypoints: path::walk(&self.world, from, view, 0.0, self.bounds.0, self.bounds.1),
                target,
            },
            Shape::Gallery(g) => g.route_to_book(from, bay, p.x, target),
            Shape::Hall(h) => h.route_to_book(from, bay, p.x, target),
        };
        // The view point is out of every solid.
        if let Some(last) = route.waypoints.last_mut() {
            *last = view;
        }
        route.waypoints = self.keep_clear(from, &route.waypoints);
        route
    }

    /// Adds a point at least every metre, so that the curve of the glide keeps to the legs at the
    /// corners.
    fn keep_clear(&self, from: Vec3, waypoints: &[Vec3]) -> Vec<Vec3> {
        let mut out = Vec::with_capacity(waypoints.len() * 2);
        let mut prev = from;
        for &next in waypoints {
            let level = (next.y - prev.y).abs() < 0.01;
            let floor_y = next.y - EYE;
            if !level {
                out.push(next);
                prev = next;
                continue;
            }
            let legs = if path::leg_clear(&self.world, prev, next, floor_y, 0.08) {
                vec![next]
            } else {
                let pad = Vec3::new(4.0, 0.0, 4.0);
                let lo = Vec3::new(prev.x.min(next.x), 0.0, prev.z.min(next.z)) - pad;
                let hi = Vec3::new(prev.x.max(next.x), 0.0, prev.z.max(next.z)) + pad;
                let lo = Vec3::new(lo.x.max(self.bounds.0.x), 0.0, lo.z.max(self.bounds.0.z));
                let hi = Vec3::new(hi.x.min(self.bounds.1.x), 0.0, hi.z.min(self.bounds.1.z));
                path::walk(&self.world, prev, next, floor_y, lo, hi)
            };
            for p in legs {
                let n = ((p - prev).flat_length() / 1.0).ceil().max(1.0) as usize;
                for k in 1..n {
                    out.push(prev.lerp(p, k as f64 / n as f64));
                }
                out.push(p);
                prev = p;
            }
        }
        out
    }

    pub fn route_to_place(&self, from: Vec3, place: usize) -> Option<Route> {
        let mut route = match &self.shape {
            Shape::Gallery(g) => self.places.get(place).map(|p| g.route_to_run(from, p)),
            Shape::Hall(h) => (place < self.places.len()).then(|| h.route_to_room(from, place)),
            Shape::Room { .. } => None,
        }?;
        route.waypoints = self.keep_clear(from, &route.waypoints);
        Some(route)
    }

    pub fn route_to_read(&self, from: Vec3) -> Option<ReadRoute> {
        let floor_y = from.y - EYE;
        let mut candidates: Vec<(f64, usize)> = self
            .reading_places
            .iter()
            .enumerate()
            .filter(|(_, p)| (p.floor_y - floor_y).abs() < 0.3)
            .map(|(i, p)| ((p.stand - from).flat_length(), i))
            .filter(|(d, _)| *d <= READ_REACH)
            .collect();
        candidates.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut best: Option<ReadRoute> = None;
        for (straight, i) in candidates {
            if best.as_ref().is_some_and(|b| b.length <= straight) {
                break;
            }
            let p = &self.reading_places[i];
            let pad = Vec3::new(3.0, 0.0, 3.0);
            let lo = Vec3::new(from.x.min(p.stand.x), 0.0, from.z.min(p.stand.z)) - pad;
            let hi = Vec3::new(from.x.max(p.stand.x), 0.0, from.z.max(p.stand.z)) + pad;
            let lo = Vec3::new(lo.x.max(self.bounds.0.x), 0.0, lo.z.max(self.bounds.0.z));
            let hi = Vec3::new(hi.x.min(self.bounds.1.x), 0.0, hi.z.min(self.bounds.1.z));
            let walk = path::walk(&self.world, from, p.stand, floor_y, lo, hi);
            let walk = self.keep_clear(from, &walk);
            // A way that the search did not find goes through a solid.
            let mut prev = Vec3::new(from.x, floor_y + EYE, from.z);
            let mut length = 0.0;
            let mut open = true;
            for &w in &walk {
                if !path::leg_clear(&self.world, prev, w, floor_y, 0.0) {
                    open = false;
                    break;
                }
                length += (w - prev).flat_length();
                prev = w;
            }
            if !open || length > READ_REACH || best.as_ref().is_some_and(|b| b.length <= length) {
                continue;
            }
            let mut waypoints = walk;
            waypoints.push(p.eye);
            best = Some(ReadRoute {
                place: i,
                route: Route {
                    waypoints,
                    target: p.look,
                },
                length,
            });
        }
        best
    }

    pub fn waypoints(&self) -> Waypoints {
        match &self.shape {
            Shape::Room { .. } => Waypoints::default(),
            Shape::Gallery(g) => Waypoints {
                places: self
                    .places
                    .iter()
                    .map(|p| {
                        let eye = *g
                            .route_to_run(p.centre, p)
                            .waypoints
                            .last()
                            .expect("a route to a run ends at its eye");
                        (eye, eye)
                    })
                    .collect(),
                crossings: g
                    .crossings
                    .iter()
                    .flat_map(|&z| [Vec3::new(g.aisle_x, EYE, z), Vec3::new(-g.aisle_x, EYE, z)])
                    .collect(),
                stairs_up: Vec::new(),
            },
            Shape::Hall(h) => Waypoints {
                places: (0..self.places.len()).map(|i| h.mouth(i)).collect(),
                crossings: Vec::new(),
                stairs_up: (0..h.floors - 1).map(|f| h.stair_up(f)).collect(),
            },
        }
    }

    pub fn aisles(&self) -> Vec<(f64, String, String)> {
        match &self.shape {
            Shape::Gallery(g) => g.aisles(),
            _ => Vec::new(),
        }
    }

    pub fn obstacles(&self) -> &[Obstacle] {
        match &self.shape {
            Shape::Gallery(g) => &g.obstacles,
            _ => &[],
        }
    }

    pub fn length(&self) -> f64 {
        self.bounds.1.z - self.bounds.0.z
    }

    pub fn pick(&self, origin: Vec3, dir: Vec3, max_distance: f64) -> Option<Hit> {
        let mut best = self
            .occluders
            .iter()
            .filter_map(|(lo, hi)| ray_box(origin, dir, *lo, *hi))
            .fold(max_distance, f64::min);
        let mut hit = None;
        for bay in &self.bays {
            if bay.books.is_empty() {
                continue;
            }
            let (lo, hi) = bay.bounds(0.06);
            let Some(t) = ray_box(origin, dir, lo, hi) else {
                continue;
            };
            if t > best {
                continue;
            }
            for pos in bay.books.clone() {
                if let Some(t) = ray_book(origin, dir, &self.book_transform(pos))
                    && t < best
                {
                    best = t;
                    hit = Some(Pick::Book(pos));
                }
            }
        }
        for sign in &self.signs {
            if let Some((t, _, _)) = ray_plate(
                origin,
                dir,
                sign.position,
                sign.facing,
                sign.width,
                sign.height,
            ) && t < best
            {
                best = t;
                hit = Some(Pick::Sign(sign.place));
            }
        }
        for (b, board) in self.boards.iter().enumerate() {
            let Some((t, u, w)) = ray_plate(
                origin,
                dir,
                board.position,
                board.facing,
                board.width,
                board.height,
            ) else {
                continue;
            };
            if t >= best {
                continue;
            }
            let (u, w) = (u + board.width / 2.0, board.height / 2.0 - w);
            if let Some((k, line)) = board.lines.iter().enumerate().find(|(_, l)| {
                l.kind == BoardLineKind::Line
                    && u >= l.rect[0]
                    && u <= l.rect[2]
                    && w >= l.rect[1]
                    && w <= l.rect[3]
            }) && let Some(place) = line.place
            {
                best = t;
                hit = Some(Pick::DirectoryLine {
                    board: b,
                    line: k,
                    place,
                });
            }
        }
        hit.map(|pick| Hit {
            pick,
            distance: best,
        })
    }
}

fn ray_box(o: Vec3, d: Vec3, lo: Vec3, hi: Vec3) -> Option<f64> {
    let mut t0 = 0.0f64;
    let mut t1 = f64::MAX;
    for (o, d, lo, hi) in [
        (o.x, d.x, lo.x, hi.x),
        (o.y, d.y, lo.y, hi.y),
        (o.z, d.z, lo.z, hi.z),
    ] {
        if d.abs() < 1e-12 {
            if o < lo || o > hi {
                return None;
            }
            continue;
        }
        let (a, b) = ((lo - o) / d, (hi - o) / d);
        t0 = t0.max(a.min(b));
        t1 = t1.min(a.max(b));
        if t0 > t1 {
            return None;
        }
    }
    Some(t0)
}

fn ray_book(o: Vec3, d: Vec3, t: &BookTransform) -> Option<f64> {
    let rel = o - t.centre;
    let local = |v: Vec3| Vec3::new(v.dot(t.right), v.dot(t.up), v.dot(t.normal));
    let half = t.size * 0.5;
    ray_box(local(rel), local(d), Vec3::ZERO - half, half)
}

fn ray_plate(
    o: Vec3,
    d: Vec3,
    centre: Vec3,
    facing: f64,
    w: f64,
    h: f64,
) -> Option<(f64, f64, f64)> {
    let n = facing_vector(facing);
    let dn = d.dot(n);
    if dn > -1e-9 {
        return None;
    }
    let t = (centre - o).dot(n) / dn;
    if t < 0.0 {
        return None;
    }
    let p = o + d * t - centre;
    let u = p.dot(facing_right(facing));
    let up = p.y;
    (u.abs() <= w / 2.0 && up.abs() <= h / 2.0).then_some((t, u, up))
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
