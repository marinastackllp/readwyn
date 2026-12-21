//! The reading nook (1 to 200 books): a small room with one built-in bookcase under a
//! high window, an armchair, a reading lamp, a side table, and a large plant.

use std::f64::consts::FRAC_PI_2;

use crate::movement::Vec3;

use super::bay::{BAY_DEPTH, BAY_HEIGHT, BAY_WIDTH, Bay, BayRole};
use super::draft::{Draft, Shape, v};
use super::scene::{
    FurnitureKind, Material, ObjectKind, Opening, OpeningKind, Part, RoomKind, View, Window,
};
use super::shelves::{ShelfRef, pack_nook};

/// The room: x from -2.2 to 2.2, z from -2 to 2, 2.7 m high. The bookcase stands on the
/// north wall (z = -2); the door is in the south wall.
const X0: f64 = -2.2;
const X1: f64 = 2.2;
const Z0: f64 = -2.0;
const Z1: f64 = 2.0;
const HEIGHT: f64 = 2.7;
const WALL: f64 = 0.2;
/// The north wall is thinner, so that the sun reaches deep into the room.
const NORTH_WALL: f64 = 0.12;
/// The high window of the north wall: x and y.
const WIN: [f64; 4] = [0.25, 1.85, 1.72, 2.42];
/// The left side of the bay.
const BAY_X: f64 = -1.3;
const STILE: f64 = 0.05;

/// The order of the shelves: the shelf at eye height (shelf 5 of 7), then the shelves
/// below it, then the shelves above it.
pub const NOOK_SHELVES: [usize; 7] = [4, 3, 2, 1, 0, 5, 6];

/// Builds the reading nook. The books take the shelves in the order of [`NOOK_SHELVES`],
/// packed by `pack_nook` (the spare space of a section, and the tight layout in which the
/// books lean at most 0.5°). The shelves without books hold objects, so that the bookcase
/// looks styled, not unfinished: shelf 7 a plant and a vase, shelf 6 a print and a vase,
/// shelf 4 a glazed vase, shelf 3 a vase and a bookend, and shelves 1 and 2 linen boxes.
/// The renderer chooses the model of each slot: a vase slot can show a bowl.
pub(crate) fn build(d: &mut Draft) -> bool {
    let front = Z0 + BAY_DEPTH + 0.02;
    let bay = Bay::new(
        v(BAY_X, 0.0, front),
        v(1.0, 0.0, 0.0),
        v(0.0, 0.0, 1.0),
        BayRole::Nook,
    );
    d.bays.push(bay);
    let shelves: Vec<ShelfRef> = NOOK_SHELVES
        .iter()
        .map(|&shelf| ShelfRef { bay: 0, shelf })
        .collect();
    let sections = d.family_runs();
    let Some(packing) = pack_nook(d.items, &sections, &shelves) else {
        return false;
    };
    d.placed = packing.placed;
    for (shelf, x, text) in packing.labels {
        d.shelf_label(shelf, x, &text, 0.095);
    }
    for (shelf, x) in packing.bookends {
        d.bookend(shelf, x, 0.15);
    }

    // The shelves without books hold objects, so that the bookcase looks styled.
    let used: Vec<bool> = (0..7)
        .map(|i| d.placed.iter().any(|p| p.shelf.shelf == i))
        .collect();
    let free = |i: usize| !used[i];
    if free(6) {
        d.shelf_object(0, 6, 0.62, -0.15, ObjectKind::Plant, plant_size(1.15), 0.0);
        d.shelf_object(0, 6, 0.2, -0.15, ObjectKind::Vase, vase_size(0.2), 0.0);
    }
    if free(5) {
        d.shelf_object(
            0,
            5,
            0.3,
            -0.27,
            ObjectKind::Print,
            v(0.2, 0.25, 0.02),
            -0.12,
        );
        d.shelf_object(0, 5, 0.68, -0.15, ObjectKind::Vase, vase_size(0.16), 0.0);
    }
    if free(3) {
        d.shelf_object(
            0,
            3,
            0.3,
            -0.15,
            ObjectKind::GlazedVase,
            vase_size(0.14),
            0.0,
        );
    }
    if free(2) {
        d.shelf_object(0, 2, 0.66, -0.15, ObjectKind::Vase, vase_size(0.12), 0.0);
        d.shelf_object(
            0,
            2,
            0.22,
            -0.08,
            ObjectKind::Bookend,
            v(0.1, 0.15, 0.11),
            0.0,
        );
    }
    for (shelf, x) in [(1, 0.22), (1, 0.66), (0, 0.22), (0, 0.66)] {
        if free(shelf) {
            let h = (d.bays[0].shelves[shelf].clear - 0.04).min(0.22);
            d.shelf_object(
                0,
                shelf,
                x,
                -0.16,
                ObjectKind::StorageBox,
                v(0.4, h, 0.27),
                0.0,
            );
        }
    }

    let n = Z0;
    let a = &mut d.arch;
    a.rooms.push(super::scene::Room {
        kind: RoomKind::Nook,
        floor: 0,
        min: v(X0, 0.0, Z0),
        max: v(X1, HEIGHT, Z1),
    });
    let north = a.wall(
        v(X0, 0.0, n - NORTH_WALL),
        v(X1, HEIGHT, n),
        v(0.0, 0.0, 1.0),
    );
    a.walls[north].openings.push(Opening {
        kind: OpeningKind::Window,
        from: WIN[0],
        to: WIN[1],
        bottom: WIN[2],
        top: WIN[3],
    });
    a.wall(
        v(X0 - WALL, 0.0, Z0 - WALL),
        v(X0, HEIGHT, Z1 + WALL),
        v(1.0, 0.0, 0.0),
    );
    a.wall(
        v(X1, 0.0, Z0 - WALL),
        v(X1 + WALL, HEIGHT, Z1 + WALL),
        v(-1.0, 0.0, 0.0),
    );
    a.wall(v(X0, 0.0, Z1), v(X1, HEIGHT, Z1 + WALL), v(0.0, 0.0, -1.0));
    a.slab(
        v(X0, -0.05, Z0),
        v(X1, 0.0, Z1),
        Material::Floor,
        Part::Floor,
    );
    a.slab(
        v(X0 - WALL, HEIGHT, Z0 - WALL),
        v(X1 + WALL, HEIGHT + 0.1, Z1 + WALL),
        Material::Plaster,
        Part::Ceiling,
    );
    a.slab(
        v(X0, 0.0, Z1 - 0.012),
        v(X1, 0.07, Z1),
        Material::Oak,
        Part::Skirting,
    );
    a.slab(
        v(X0, 0.0, Z0),
        v(X0 + 0.012, 0.07, Z1),
        Material::Oak,
        Part::Skirting,
    );
    a.slab(
        v(X1 - 0.012, 0.0, Z0),
        v(X1, 0.07, Z1),
        Material::Oak,
        Part::Skirting,
    );
    a.slab(
        v(WIN[0] - 0.02, WIN[2] - 0.03, n - NORTH_WALL),
        v(WIN[1] + 0.02, WIN[2], n + 0.05),
        Material::Oak,
        Part::Sill,
    );
    a.windows.push(Window {
        centre: v((WIN[0] + WIN[1]) / 2.0, (WIN[2] + WIN[3]) / 2.0, n - 0.085),
        width: WIN[1] - WIN[0],
        height: WIN[3] - WIN[2],
        inward: v(0.0, 0.0, 1.0),
        depth: NORTH_WALL,
        mullions: 1,
        transoms: Vec::new(),
        view: View::Sky,
    });
    for (x0, x1) in [
        (BAY_X - STILE, BAY_X),
        (BAY_X + BAY_WIDTH, BAY_X + BAY_WIDTH + STILE),
    ] {
        a.slab(
            v(x0, 0.0, n),
            v(x1, HEIGHT, front),
            Material::Birch,
            Part::Surround,
        );
    }
    a.slab(
        v(BAY_X, BAY_HEIGHT, n),
        v(BAY_X + BAY_WIDTH, HEIGHT, front),
        Material::Birch,
        Part::Surround,
    );
    a.doors.push(super::scene::Door {
        position: v(-1.2, 0.0, Z1),
        width: 0.9,
        height: 2.05,
        facing: std::f64::consts::PI,
        double: false,
    });

    a.furniture(
        FurnitureKind::Armchair,
        v(0.95, 0.0, -0.75),
        -0.6,
        v(0.78, 0.95, 0.78),
    );
    a.floor_lamp(v(1.62, 0.0, -1.4), -2.5);
    a.furniture(
        FurnitureKind::SideTable,
        v(0.1, 0.0, -1.12),
        0.0,
        v(0.48, 0.55, 0.48),
    );
    a.furniture(
        FurnitureKind::Rug,
        v(0.45, 0.0, -0.45),
        0.0,
        v(2.1, 0.008, 1.5),
    );
    a.sun_from(v(4.3, 7.0, -5.9), v(-0.2, 0.0, -0.4), 3.5);
    d.table_object(v(0.04, 0.552, -1.1), ObjectKind::Vase, vase_size(0.13));
    d.floor_object(
        v(-1.85, 0.0, -1.55),
        ObjectKind::Plant,
        plant_size(3.2),
        0.0,
    );
    d.wall_object(v(X0 + 0.012, 1.55, -0.2), FRAC_PI_2, v(0.62, 0.82, 0.02));

    d.solid(v(-4.0, -0.3, -4.0), v(4.0, 0.0, 4.0), true);
    d.solid(v(X0 - 1.0, 0.0, n - 1.0), v(X1 + 1.0, 4.0, n), true);
    d.solid(v(X0 - 1.0, 0.0, Z0 - 1.0), v(X0, 4.0, Z1 + 1.0), true);
    d.solid(v(X1, 0.0, Z0 - 1.0), v(X1 + 1.0, 4.0, Z1 + 1.0), true);
    d.solid(v(X0 - 1.0, 0.0, Z1), v(X1 + 1.0, 4.0, Z1 + 1.0), true);
    d.solid(
        v(BAY_X - STILE, 0.0, n),
        v(BAY_X + BAY_WIDTH + STILE, HEIGHT, front),
        false,
    );
    d.solid(v(0.45, 0.0, -1.25), v(1.45, 0.95, -0.25), true);
    d.solid(v(1.45, 0.0, -1.57), v(1.79, 1.6, -1.23), true);
    d.solid(v(-0.16, 0.0, -1.38), v(0.36, 0.56, -0.86), true);
    d.solid(v(-2.1, 0.0, -1.8), v(-1.6, 1.2, -1.3), true);

    d.spawn = d.pose(0.0, 0.0, 1.35, 0.12, -0.05);
    d.views = vec![
        ("overview", d.pose(0.0, 0.0, 1.35, 0.12, -0.05)),
        ("shelf", d.pose(-0.85, 0.0, -1.08, 0.0, -0.42)),
        ("near", d.pose(-0.95, 0.0, -1.24, 0.0, -0.62)),
        ("chair", d.pose(1.6, 0.0, 1.3, 0.75, -0.12)),
    ];
    d.shape = Shape::Room {
        view_distance: 0.75,
    };
    d.bounds = (v(X0, 0.0, Z0), v(X1, HEIGHT, Z1));
    true
}

/// The size of a plant of the prototype at `scale`: its pot and its leaves.
pub(crate) fn plant_size(scale: f64) -> Vec3 {
    v(0.22 * scale, 0.34 * scale, 0.22 * scale)
}

pub(crate) fn vase_size(h: f64) -> Vec3 {
    v(0.55 * h, h, 0.55 * h)
}
