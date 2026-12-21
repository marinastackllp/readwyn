//! The state of a layout while a tier builds it, and the helpers that the tiers share.

use ryn_api::Library3dBook;

use crate::movement::{EYE, Pose, Rise, Solid, Vec3};
use crate::order::{Shelved, family_sections, genre_sections};
use crate::rng::Rng;
use crate::signs::Directory;

use super::bay::{BOARD, Bay};
use super::gallery::GalleryShape;
use super::hall::HallShape;
use super::scene::{Architecture, ObjectKind, ObjectSlot, Spot};
use super::shelves::{Item, Placed, SectionRun, ShelfRef};
use super::{Bookend, DirectoryBoard, Label, LabelKind, Place, Sign};

pub(crate) const fn v(x: f64, y: f64, z: f64) -> Vec3 {
    Vec3::new(x, y, z)
}

/// What the routes of a tier need to know of its space.
#[derive(Debug, Clone)]
pub(crate) enum Shape {
    /// One room (the nook and the home library): the view of a book is straight in front
    /// of its bay, `view_distance` from the front.
    Room {
        view_distance: f64,
    },
    Gallery(GalleryShape),
    Hall(Box<HallShape>),
}

pub(crate) struct Draft<'a> {
    pub books: &'a [Library3dBook],
    pub order: &'a [Shelved],
    pub items: &'a [Item],
    pub bays: Vec<Bay>,
    /// The place of each book, in shelf order.
    pub placed: Vec<Placed>,
    pub labels: Vec<Label>,
    pub bookends: Vec<Bookend>,
    pub places: Vec<Place>,
    pub signs: Vec<Sign>,
    pub boards: Vec<DirectoryBoard>,
    pub directory: Option<Directory>,
    pub objects: Vec<ObjectSlot>,
    pub arch: Architecture,
    pub solids: Vec<Solid>,
    /// The boxes that hide what is behind them from a pick.
    pub occluders: Vec<(Vec3, Vec3)>,
    pub spawn: Pose,
    pub views: Vec<(&'static str, Pose)>,
    pub shape: Shape,
    pub bounds: (Vec3, Vec3),
}

impl<'a> Draft<'a> {
    pub fn new(books: &'a [Library3dBook], order: &'a [Shelved], items: &'a [Item]) -> Draft<'a> {
        Draft {
            books,
            order,
            items,
            bays: Vec::new(),
            placed: Vec::new(),
            labels: Vec::new(),
            bookends: Vec::new(),
            places: Vec::new(),
            signs: Vec::new(),
            boards: Vec::new(),
            directory: None,
            objects: Vec::new(),
            arch: Architecture::new(),
            solids: Vec::new(),
            occluders: Vec::new(),
            spawn: Pose::default(),
            views: Vec::new(),
            shape: Shape::Room {
                view_distance: 0.75,
            },
            bounds: (Vec3::ZERO, Vec3::ZERO),
        }
    }

    pub fn family_runs(&self) -> Vec<SectionRun> {
        family_sections(self.order)
            .into_iter()
            .map(|s| SectionRun {
                text: s.key.label().to_owned(),
                range: s.range,
            })
            .collect()
    }

    pub fn genre_runs(&self) -> Vec<SectionRun> {
        genre_sections(self.order)
            .into_iter()
            .map(|s| SectionRun {
                text: s.key.label().to_owned(),
                range: s.range,
            })
            .collect()
    }

    /// The camera of a player whose feet are at (x, y, z).
    pub fn pose(&self, x: f64, y: f64, z: f64, yaw: f64, pitch: f64) -> Pose {
        Pose {
            eye: v(x, y + EYE, z),
            yaw,
            pitch,
        }
    }

    /// A piece of furniture with its back to a wall: `position` is the middle of its foot,
    /// `facing` a multiple of a quarter turn, `size` its width, height, and depth. The solid
    /// covers it and `reach` metres in front of it (the chair of a desk).
    pub fn against_wall(
        &mut self,
        kind: super::scene::FurnitureKind,
        position: Vec3,
        facing: f64,
        size: Vec3,
        reach: f64,
    ) {
        self.arch.furniture(kind, position, facing, size);
        let (f, r) = (
            super::scene::facing_vector(facing),
            super::scene::facing_right(facing),
        );
        let corners = [
            position + r * (size.x / 2.0) - f * (size.z / 2.0),
            position - r * (size.x / 2.0) - f * (size.z / 2.0),
            position + r * (size.x / 2.0) + f * (size.z / 2.0 + reach),
            position - r * (size.x / 2.0) + f * (size.z / 2.0 + reach),
        ];
        let lo = corners.iter().fold(v(f64::MAX, 0.0, f64::MAX), |a, c| {
            v(a.x.min(c.x), 0.0, a.z.min(c.z))
        });
        let hi = corners.iter().fold(v(f64::MIN, 0.0, f64::MIN), |a, c| {
            v(a.x.max(c.x), 0.0, a.z.max(c.z))
        });
        self.solid(
            v(lo.x, position.y, lo.z),
            v(hi.x, position.y + size.y.max(0.9), hi.z),
            true,
        );
    }

    pub fn solid(&mut self, min: Vec3, max: Vec3, occludes: bool) {
        self.solids.push(Solid::cuboid(min, max));
        if occludes {
            self.occluders.push((min, max));
        }
    }

    pub fn ramp(&mut self, min: Vec3, max: Vec3, rise: Rise, low_top: f64) {
        self.solids.push(Solid::ramp(min, max, rise, low_top));
    }

    /// A small brass label on the edge of a shelf, `width` wide, its middle at `x`.
    pub fn shelf_label(&mut self, shelf: ShelfRef, x: f64, text: &str, width: f64) {
        let bay = &self.bays[shelf.bay];
        let y = bay.shelves[shelf.shelf].y - BOARD / 2.0;
        self.labels.push(Label {
            kind: LabelKind::ShelfEdge,
            text: text.to_owned(),
            bay: shelf.bay,
            shelf: Some(shelf.shelf),
            position: bay.point(x, y, 0.0012),
            facing: bay.facing(),
            width,
            height: 0.0175,
        });
    }

    /// A bookend of thin dark steel whose upright stands at `x`.
    pub fn bookend(&mut self, shelf: ShelfRef, x: f64, height: f64) {
        let bay = &self.bays[shelf.bay];
        self.bookends.push(Bookend {
            bay: shelf.bay,
            shelf: shelf.shelf,
            position: bay.point(x + 0.004, bay.shelves[shelf.shelf].y, -0.08),
            facing: bay.facing(),
            height,
        });
    }

    /// The label after the last book of each section that takes whole shelves, and the
    /// bookend after it where the shelf has room.
    pub fn section_marks(
        &mut self,
        sections: &[super::shelves::PlacedSection],
        width: f64,
        bookend: f64,
    ) {
        for sec in sections {
            if sec.range.is_empty() {
                continue;
            }
            let (first, last) = (sec.range.start, sec.range.end - 1);
            let a = self.placed[first];
            self.shelf_label(a.shelf, super::bay::SIDE + 0.07, &sec.text, width);
            let b = self.placed[last];
            let x = b.x + self.items[last].size.thickness / 2.0 + 0.004;
            if x + 0.02 < super::bay::BAY_WIDTH - super::bay::SIDE {
                self.bookend(b.shelf, x, bookend);
            }
        }
    }

    fn object(
        &mut self,
        kind: ObjectKind,
        spot: Spot,
        position: Vec3,
        facing: f64,
        size: Vec3,
        tilt: f64,
    ) {
        let seed = (self.objects.len() as u32).wrapping_mul(2_654_435_761) ^ 0x5bd1_e995;
        self.objects.push(ObjectSlot {
            kind,
            spot,
            position,
            facing,
            size,
            tilt,
            seed,
        });
    }

    /// An object on shelf `shelf` of bay `bay`, at bay-local `x` and `z`.
    #[allow(clippy::too_many_arguments)]
    pub fn shelf_object(
        &mut self,
        bay: usize,
        shelf: usize,
        x: f64,
        z: f64,
        kind: ObjectKind,
        size: Vec3,
        tilt: f64,
    ) {
        let b = &self.bays[bay];
        let position = b.point(x, b.shelves[shelf].y, z);
        let facing = b.facing();
        self.object(
            kind,
            Spot::Shelf { bay, shelf },
            position,
            facing,
            size,
            tilt,
        );
    }

    pub fn floor_object(&mut self, position: Vec3, kind: ObjectKind, size: Vec3, facing: f64) {
        self.object(kind, Spot::Floor, position, facing, size, 0.0);
    }

    pub fn table_object(&mut self, position: Vec3, kind: ObjectKind, size: Vec3) {
        self.object(kind, Spot::Table, position, 0.0, size, 0.0);
    }

    /// A framed print on a wall: `position` is its middle.
    pub fn wall_object(&mut self, position: Vec3, facing: f64, size: Vec3) {
        self.object(ObjectKind::Print, Spot::Wall, position, facing, size, 0.0);
    }

    /// Styles a bay or the shelves of a bay without books. `full` puts linen boxes on the
    /// two lowest shelves and three objects; else boxes on the lowest shelf and one
    /// object in two bays out of three. `skip` lists the shelves that hold books.
    pub fn dress_bay(&mut self, bay: usize, seed: u64, full: bool, skip: &[usize]) {
        let mut rng = Rng::new(seed.wrapping_mul(7919).wrapping_add(13));
        let boxes: &[usize] = if full { &[0, 1] } else { &[0] };
        for &shelf in boxes {
            if skip.contains(&shelf) {
                continue;
            }
            let h = (self.bays[bay].shelves[shelf].clear - 0.04).min(0.22);
            for x in [0.24, 0.66] {
                self.shelf_object(
                    bay,
                    shelf,
                    x,
                    -0.16,
                    ObjectKind::StorageBox,
                    v(0.4, h, 0.27),
                    0.0,
                );
            }
        }
        const PLANS: [[(usize, ObjectKind); 3]; 4] = [
            [
                (3, ObjectKind::Plant),
                (4, ObjectKind::Print),
                (5, ObjectKind::Vase),
            ],
            [
                (2, ObjectKind::Vase),
                (4, ObjectKind::Plant),
                (5, ObjectKind::Print),
            ],
            [
                (3, ObjectKind::Print),
                (5, ObjectKind::Plant),
                (6, ObjectKind::Vase),
            ],
            [
                (2, ObjectKind::Plant),
                (4, ObjectKind::Vase),
                (6, ObjectKind::Print),
            ],
        ];
        let plan = *rng.pick(&PLANS);
        let chosen: Vec<(usize, ObjectKind)> = if full {
            plan.to_vec()
        } else if rng.chance(0.67) {
            vec![plan[rng.int(0, 2) as usize]]
        } else {
            Vec::new()
        };
        for (shelf, kind) in chosen {
            if skip.contains(&shelf) || shelf >= self.bays[bay].shelves.len() {
                continue;
            }
            let x = rng.range(0.25, 0.65);
            match kind {
                ObjectKind::Vase => {
                    let h = rng.range(0.16, 0.24);
                    let k = if rng.chance(0.5) {
                        ObjectKind::Vase
                    } else {
                        ObjectKind::GlazedVase
                    };
                    self.shelf_object(bay, shelf, x, -0.15, k, super::nook::vase_size(h), 0.0);
                    if rng.chance(0.5) {
                        let h2 = h * 0.7;
                        let x2 = (x + 0.13).min(0.78);
                        self.shelf_object(
                            bay,
                            shelf,
                            x2,
                            -0.17,
                            ObjectKind::Vase,
                            super::nook::vase_size(h2),
                            0.0,
                        );
                    }
                }
                ObjectKind::Plant => {
                    let k = rng.range(1.0, 1.3);
                    self.shelf_object(
                        bay,
                        shelf,
                        x,
                        -0.15,
                        ObjectKind::Plant,
                        super::nook::plant_size(k),
                        0.0,
                    );
                }
                _ => {
                    let w = rng.range(0.2, 0.26);
                    self.shelf_object(
                        bay,
                        shelf,
                        x,
                        -0.27,
                        ObjectKind::Print,
                        v(w, w * 1.25, 0.02),
                        -0.12,
                    );
                }
            }
        }
    }

    pub fn shelves_with_books(&self, bay: usize) -> Vec<usize> {
        let mut out: Vec<usize> = self
            .placed
            .iter()
            .filter(|p| p.shelf.bay == bay)
            .map(|p| p.shelf.shelf)
            .collect();
        out.sort_unstable();
        out.dedup();
        out
    }
}
