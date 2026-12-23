//! In metres, y up. A `facing` turns the front of a thing (local +z) to (sin facing, 0, cos
//! facing).
//! It is not the yaw of the camera: [`crate::movement::Pose`] looks along -z at yaw 0.

use crate::movement::Vec3;

pub fn facing_vector(facing: f64) -> Vec3 {
    Vec3::new(facing.sin(), 0.0, facing.cos())
}

pub fn facing_right(facing: f64) -> Vec3 {
    Vec3::new(facing.cos(), 0.0, -facing.sin())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Material {
    Plaster,
    Birch,
    Oak,
    Floor,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Part {
    Floor,
    Ceiling,
    Beam,
    Skirting,
    Sill,
    WindowFrame,
    Surround,
    UpperTier,
    Cornice,
    Gallery,
    Fascia,
    Joist,
    Bridge,
    Step,
    Landing,
    Parapet,
    Spine,
    DoorFrame,
    Mass,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Slab {
    pub min: Vec3,
    pub max: Vec3,
    pub material: Material,
    pub part: Part,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpeningKind {
    Window,
    Doorway,
}

/// `from` and `to` are world coordinates along the long axis of the wall.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Opening {
    pub kind: OpeningKind,
    pub from: f64,
    pub to: f64,
    pub bottom: f64,
    pub top: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Wall {
    pub min: Vec3,
    pub max: Vec3,
    pub inward: Vec3,
    pub openings: Vec<Opening>,
}

impl Wall {
    pub fn along_x(&self) -> bool {
        self.max.x - self.min.x >= self.max.z - self.min.z
    }

    pub fn pieces(&self) -> Vec<(Vec3, Vec3)> {
        let ax = self.along_x();
        let (lo, hi) = if ax {
            (self.min.x, self.max.x)
        } else {
            (self.min.z, self.max.z)
        };
        let piece = |a: f64, b: f64, y0: f64, y1: f64| {
            let (mut mn, mut mx) = (self.min, self.max);
            if ax {
                mn.x = a;
                mx.x = b;
            } else {
                mn.z = a;
                mx.z = b;
            }
            mn.y = y0;
            mx.y = y1;
            (mn, mx)
        };
        let mut openings = self.openings.clone();
        openings.sort_by(|a, b| a.from.total_cmp(&b.from));
        let mut out = Vec::new();
        let mut at = lo;
        for o in &openings {
            if o.from > at + 1e-9 {
                out.push(piece(at, o.from, self.min.y, self.max.y));
            }
            if o.bottom > self.min.y + 1e-9 {
                out.push(piece(o.from, o.to, self.min.y, o.bottom));
            }
            if o.top < self.max.y - 1e-9 {
                out.push(piece(o.from, o.to, o.top, self.max.y));
            }
            at = at.max(o.to);
        }
        if hi > at + 1e-9 {
            out.push(piece(at, hi, self.min.y, self.max.y));
        }
        out
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View {
    Sky,
    Landscape,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Window {
    pub centre: Vec3,
    pub width: f64,
    pub height: f64,
    pub inward: Vec3,
    pub depth: f64,
    pub mullions: usize,
    /// Heights above the bottom of the glass.
    pub transoms: Vec<f64>,
    pub view: View,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Door {
    pub position: Vec3,
    pub width: f64,
    pub height: f64,
    pub facing: f64,
    pub double: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Room {
    pub kind: RoomKind,
    pub floor: usize,
    pub min: Vec3,
    pub max: Vec3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoomKind {
    Nook,
    Home,
    Gallery,
    Hall,
    BookRoom(usize),
    ReadingRoom(usize),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Flight {
    pub min: Vec3,
    pub max: Vec3,
    /// +1 along +z, -1 along -z.
    pub climbs: f64,
    pub steps: usize,
    pub rise: f64,
    pub going: f64,
    pub foot: f64,
    pub top: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Railing {
    pub from: Vec3,
    pub to: Vec3,
    pub height: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Seats {
    Benches,
    Chairs,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FurnitureKind {
    /// `size` is the table with its seats.
    ReadingTable {
        seats: Seats,
        chairs_per_side: usize,
    },
    Bench,
    Armchair,
    FloorLamp,
    SideTable,
    Rug,
    /// It leans from its foot (`position`) to the rail; `size.y` is the height of the rail.
    Ladder,
    /// `size.x` is its length, `position` its middle.
    Rail,
    /// `size` is the desk without its chair (local +z); the solid takes the chair too.
    Desk,
    Cabinet,
    Stove,
    LowTable,
    /// It holds other books of the owner, not books of the library.
    Bookcase,
    Sofa,
    CoatStand,
    UmbrellaStand,
    /// `position` is the middle of the board on the face of the wall.
    NoticeBoard,
    Trolley,
    MagazineRack,
    Stool,
}

/// `position` is the middle of the foot. `size` is the width along local x, the height, and the
/// depth along local z.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Furniture {
    pub kind: FurnitureKind,
    pub position: Vec3,
    pub facing: f64,
    pub size: Vec3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ObjectKind {
    Plant,
    Vase,
    GlazedVase,
    Print,
    StorageBox,
    Bookend,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spot {
    Shelf { bay: usize, shelf: usize },
    Floor,
    Wall,
    Table,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ObjectSlot {
    pub kind: ObjectKind,
    pub spot: Spot,
    /// The middle of the foot of the object, or of the object itself on a wall.
    pub position: Vec3,
    pub facing: f64,
    pub size: Vec3,
    pub tilt: f64,
    pub seed: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LampKind {
    Floor,
    Table,
    Pendant,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lamp {
    pub kind: LampKind,
    pub position: Vec3,
    pub ceiling: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sun {
    /// From the scene toward the sun.
    pub direction: Vec3,
    /// The point that the shadow map centres on, and its half size.
    pub target: Vec3,
    pub extent: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Architecture {
    pub rooms: Vec<Room>,
    pub walls: Vec<Wall>,
    pub slabs: Vec<Slab>,
    pub windows: Vec<Window>,
    pub doors: Vec<Door>,
    pub flights: Vec<Flight>,
    pub railings: Vec<Railing>,
    pub furniture: Vec<Furniture>,
    pub lamps: Vec<Lamp>,
    pub sun: Sun,
}

impl Architecture {
    pub(crate) fn new() -> Architecture {
        Architecture {
            rooms: Vec::new(),
            walls: Vec::new(),
            slabs: Vec::new(),
            windows: Vec::new(),
            doors: Vec::new(),
            flights: Vec::new(),
            railings: Vec::new(),
            furniture: Vec::new(),
            lamps: Vec::new(),
            sun: Sun {
                direction: Vec3::new(0.0, 1.0, 0.0),
                target: Vec3::ZERO,
                extent: 5.0,
            },
        }
    }

    pub(crate) fn slab(&mut self, min: Vec3, max: Vec3, material: Material, part: Part) {
        self.slabs.push(Slab {
            min,
            max,
            material,
            part,
        });
    }

    pub(crate) fn wall(&mut self, min: Vec3, max: Vec3, inward: Vec3) -> usize {
        self.walls.push(Wall {
            min,
            max,
            inward,
            openings: Vec::new(),
        });
        self.walls.len() - 1
    }

    pub(crate) fn sun_from(&mut self, position: Vec3, target: Vec3, extent: f64) {
        let d = position - target;
        self.sun = Sun {
            direction: d * (1.0 / d.length()),
            target,
            extent,
        };
    }

    pub(crate) fn furniture(
        &mut self,
        kind: FurnitureKind,
        position: Vec3,
        facing: f64,
        size: Vec3,
    ) {
        self.furniture.push(Furniture {
            kind,
            position,
            facing,
            size,
        });
    }

    pub(crate) fn floor_lamp(&mut self, position: Vec3, facing: f64) {
        self.furniture(
            FurnitureKind::FloorLamp,
            position,
            facing,
            Vec3::new(0.62, 1.55, 0.38),
        );
        let r = facing_right(facing);
        self.lamps.push(Lamp {
            kind: LampKind::Floor,
            position: position + r * 0.42 + Vec3::new(0.0, 1.36, 0.0),
            ceiling: None,
        });
    }

    pub(crate) fn reading_table(
        &mut self,
        cx: f64,
        cz: f64,
        y: f64,
        length: f64,
        along_x: bool,
        seats: Seats,
    ) -> [f64; 4] {
        let half = 1.04;
        let chairs = (length / 0.75).floor().max(2.0) as usize;
        self.furniture(
            FurnitureKind::ReadingTable {
                seats,
                chairs_per_side: if seats == Seats::Chairs { chairs } else { 0 },
            },
            Vec3::new(cx, y, cz),
            if along_x {
                std::f64::consts::FRAC_PI_2
            } else {
                0.0
            },
            Vec3::new(2.0 * half, 0.76, length),
        );
        let n = (length / 1.1).round().max(2.0) as usize;
        for k in 0..n {
            let v = -length / 2.0 + length * (k as f64 + 0.5) / n as f64;
            let p = if along_x {
                Vec3::new(cx + v, y + 0.76, cz)
            } else {
                Vec3::new(cx, y + 0.76, cz + v)
            };
            self.lamps.push(Lamp {
                kind: LampKind::Table,
                position: p + Vec3::new(0.0, 0.33, 0.0),
                ceiling: None,
            });
        }
        let l = length / 2.0;
        if along_x {
            [cx - l - 0.02, cz - half, cx + l + 0.02, cz + half]
        } else {
            [cx - half, cz - l - 0.02, cx + half, cz + l + 0.02]
        }
    }

    pub(crate) fn pendant(&mut self, x: f64, z: f64, ceiling: f64, shade: f64) {
        self.lamps.push(Lamp {
            kind: LampKind::Pendant,
            position: Vec3::new(x, shade, z),
            ceiling: Some(ceiling),
        });
    }
}

#[cfg(test)]
#[path = "scene_tests.rs"]
mod tests;
