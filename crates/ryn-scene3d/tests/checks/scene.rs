use std::collections::HashMap;

use ryn_api::{BookId, ReadingStatus};
use ryn_library3d::Tier;
use ryn_library3d::layout::{BAY_WIDTH, Pick, RoomKind, Spot};
use ryn_library3d::movement::{EYE, Pose, Vec3};
use ryn_render3d::{Lamp, Marker, Mesh};
use ryn_scene3d::build::{Undrawn, undrawn};
use ryn_scene3d::{HOLD, Library3d, Light, TAKE_OUT_TIME, hold_pose, quat_rotate};

use crate::libraries::{books, each_tier, hall_of_two_floors, library, small_hall};

fn scene_of(library: &Library3d, light: Light) -> Undrawn {
    let books = (0..library.len()).map(|s| library.instance(s)).collect();
    undrawn(&library.layout, books, light)
}

fn v(a: [f32; 3]) -> Vec3 {
    Vec3::new(a[0] as f64, a[1] as f64, a[2] as f64)
}

#[test]
fn every_book_has_one_instance_at_its_place_in_the_layout() {
    for (n, library) in each_tier() {
        let count = library.len();
        let scene = scene_of(&library, Light::Day).scene;
        assert_eq!(scene.books.len(), count, "{n}");
        assert!(!scene.meshes.is_empty());
        for slot in [0, count / 2, count - 1] {
            let t = library.layout.book_transform(slot);
            let i = &scene.books[slot];
            assert!(v(i.position).distance(t.centre) < 1e-4, "{n} {slot}");
            let q = i.rotation.map(|x| x as f64);
            assert!(quat_rotate(q, Vec3::new(0.0, 0.0, 1.0)).dot(t.normal) > 0.999);
            assert!(quat_rotate(q, Vec3::new(0.0, 1.0, 0.0)).dot(t.up) > 0.999);
        }
    }
}

#[test]
fn the_crosshair_picks_the_book_that_it_is_on() {
    let library = library(600);
    for slot in [0, 77, 311, 599] {
        let view = library.layout.view_of_book(slot);
        let t = library.layout.book_transform(slot);
        let target = t.centre + t.normal * (t.size.z / 2.0);
        let dir = target - view.eye;
        let dir = dir * (1.0 / dir.length());
        assert_eq!(
            library.pick(view.eye, dir),
            Some(Pick::Book(slot)),
            "slot {slot}"
        );
    }
}

#[test]
fn a_glide_ends_in_front_of_the_book() {
    let library = library(3_000);
    let start = library.entrance();
    for slot in [0, 1_499, 2_999] {
        let route = library.route_to_book(start.eye, slot);
        let end = route.end();
        let distance = end.eye.distance(library.layout.book_centre(slot));
        assert!((0.5..2.5).contains(&distance), "slot {slot}: {distance}");
        let transition = route.transition(start, false);
        assert!(transition.duration() > 0.0);
    }
}

#[test]
fn each_status_has_its_marker_and_a_book_being_read_stands_forward() {
    let mut list = books(40);
    list[3].status = Some(ReadingStatus::CurrentlyReading);
    list[3].percent_read = Some(34.0);
    list[4].status = Some(ReadingStatus::NextUp);
    list[5].status = Some(ReadingStatus::ToRead);
    list[6].status = Some(ReadingStatus::Read);
    list[7].status = Some(ReadingStatus::DidNotFinish);
    list[7].percent_read = Some(60.0);
    let ids: Vec<BookId> = list.iter().map(|b| b.id).collect();
    let library = Library3d::new(list, Tier::Nook);
    let marker = |i: usize| {
        let slot = library.slot_of(ids[i]).unwrap();
        Marker::from_bits(library.instance(slot).flags)
    };
    assert!(
        matches!(marker(3), Marker::Ribbon { progress, lead } if (progress - 0.34).abs() < 0.01 && lead == 0.0)
    );
    assert_eq!(marker(4), Marker::AccentSlip);
    assert_eq!(marker(5), Marker::PaperSlip);
    assert_eq!(marker(6), Marker::None);
    assert!(matches!(marker(7), Marker::Ribbon { lead, .. } if lead > 0.0));
    assert_eq!(marker(8), Marker::None);
}

#[test]
fn a_change_of_status_changes_the_marker_and_the_place_and_says_so() {
    let list = books(40);
    let mut library = Library3d::new(list.clone(), Tier::Nook);
    assert!(library.update_reading(&list).is_empty());
    let mut changed = list.clone();
    changed[10].status = Some(ReadingStatus::NextUp);
    changed[11].status = Some(ReadingStatus::CurrentlyReading);
    let slot = library.slot_of(changed[11].id).unwrap();
    let before = library.layout.book_transform(slot);
    let mut slots = library.update_reading(&changed);
    slots.sort();
    let mut expected = vec![library.slot_of(changed[10].id).unwrap(), slot];
    expected.sort();
    assert_eq!(slots, expected);
    assert_eq!(
        Marker::from_bits(
            library
                .instance(library.slot_of(changed[10].id).unwrap())
                .flags
        ),
        Marker::AccentSlip
    );
    let after = library.layout.book_transform(slot);
    let forward = (after.centre - before.centre).dot(after.normal);
    assert!((0.02..0.06).contains(&forward), "{forward}");
}

#[test]
fn a_book_taken_out_ends_in_the_hand_with_its_cover_toward_the_eye() {
    let library = library(600);
    let eye = Pose {
        eye: Vec3::new(0.3, EYE, -3.0),
        yaw: 0.4,
        pitch: -0.1,
    };
    let slot = 200;
    let start = library.taken_out(slot, &eye, 0.0);
    assert_eq!(start.position, library.instance(slot).position);
    let end = library.taken_out(slot, &eye, TAKE_OUT_TIME + 1.0);
    let p = v(end.position);
    assert!((p.distance(eye.eye) - HOLD).abs() < 0.02, "{p:?}");
    let q = end.rotation.map(|x| x as f64);
    let cover = quat_rotate(q, Vec3::new(1.0, 0.0, 0.0));
    let to_eye = eye.eye - p;
    let to_eye = to_eye * (1.0 / to_eye.length());
    assert!(cover.dot(to_eye) > 0.95, "{cover:?} {to_eye:?}");
    assert!(hold_pose(&eye).0.distance(p) < 1e-5);
}

fn lamp_near(lamps: &[Lamp], p: Vec3, reach: f64) -> bool {
    lamps.iter().any(|l| v(l.position).distance(p) < reach)
}

#[test]
fn the_sun_lights_the_day_and_the_lamps_light_each_shelf_and_print_at_dusk() {
    for (n, library) in each_tier() {
        let day = scene_of(&library, Light::Day).scene;
        assert!(day.sun.is_some() && day.lamps.is_empty(), "{n}");
        let dusk = scene_of(&library, Light::Dusk).scene;
        assert!(dusk.sun.is_none(), "{n}");
        let blue = dusk.background[2] > dusk.background[0] * 3.0;
        assert!(blue, "{n}: the sky {:?}", dusk.background);
        for lamp in &library.layout.architecture.lamps {
            let lit = lamp_near(&dusk.lamps, lamp.position, 0.1);
            assert!(lit, "{n}: the lamp at {:?} is off", lamp.position);
        }
        for (i, bay) in library.layout.bays.iter().enumerate() {
            let shelf = bay.shelves.last().expect("a bay has shelves");
            let top = bay.point(BAY_WIDTH / 2.0, shelf.y + shelf.clear, 0.2);
            assert!(lamp_near(&dusk.lamps, top, 0.5), "{n}: bay {i} is dark");
        }
        for print in &library.layout.objects {
            if print.spot != Spot::Wall || print.size.x < 0.3 {
                continue;
            }
            let near = lamp_near(&dusk.lamps, print.position, 1.2);
            assert!(near, "{n}: the print at {:?} is dark", print.position);
        }
    }
}

#[test]
fn the_hall_has_pendants_along_its_middle_at_dusk() {
    let library = small_hall();
    let dusk = scene_of(&library, Light::Dusk).scene;
    let rooms = &library.layout.architecture.rooms;
    let hall = rooms.iter().find(|r| r.kind == RoomKind::Hall).unwrap();
    let mid = (hall.min + hall.max) * 0.5;
    let along_x = hall.max.x - hall.min.x > hall.max.z - hall.min.z;
    let (from, to) = if along_x {
        (hall.min.x, hall.max.x)
    } else {
        (hall.min.z, hall.max.z)
    };
    let mut places: Vec<f64> = (dusk.lamps.iter())
        .map(|l| v(l.position))
        .filter(|p| p.y > hall.min.y + 2.5)
        .filter(|p| (if along_x { p.z - mid.z } else { p.x - mid.x }).abs() < 0.5)
        .map(|p| if along_x { p.x } else { p.z })
        .filter(|a| (from..to).contains(a))
        .collect();
    places.push(from);
    places.push(to);
    places.sort_by(f64::total_cmp);
    for w in places.windows(2) {
        assert!(w[1] - w[0] < 9.0, "no pendant from {} to {}", w[0], w[1]);
    }
}

#[test]
fn the_corners_of_a_room_darken() {
    let library = library(22);
    let scene = scene_of(&library, Light::Day).scene;
    let room = &library.layout.architecture.rooms[0];
    let decal: Vec<[f32; 3]> = scene
        .meshes
        .iter()
        .filter(|m| scene.materials[m.material].decal)
        .flat_map(|m| m.positions.iter().copied())
        .collect();
    let (min, max) = (room.min, room.max);
    for (x, z) in [
        (min.x, min.z),
        (min.x, max.z),
        (max.x, min.z),
        (max.x, max.z),
    ] {
        let found = decal.iter().any(|p| {
            (p[0] as f64 - x).abs() < 0.03
                && (p[2] as f64 - z).abs() < 0.03
                && (p[1] as f64 - max.y).abs() < 0.03
        });
        assert!(found, "no strip up the corner at {x} {z}");
    }
    let mid = |p: &[f32; 3], x: f64, z: f64| {
        (p[0] as f64 - x).abs() < 0.35
            && (p[2] as f64 - z).abs() < 0.35
            && (p[1] as f64 - min.y).abs() < 0.01
    };
    let (cx, cz) = ((min.x + max.x) / 2.0, (min.z + max.z) / 2.0);
    let sides = [(cx, min.z), (cx, max.z), (min.x, cz), (max.x, cz)];
    let with_strip = sides
        .iter()
        .filter(|&&(x, z)| {
            decal.iter().any(|p| mid(p, x, z))
                || decal.iter().any(|p| {
                    (p[1] as f64 - min.y).abs() < 0.01
                        && ((p[2] as f64 - z).abs() < 0.35 && (x == cx)
                            || (p[0] as f64 - x).abs() < 0.35 && (z == cz))
                })
        })
        .count();
    assert!(
        with_strip >= 3,
        "{with_strip} walls with a strip at the foot"
    );
}

#[test]
fn the_time_of_the_books_of_a_scene_grows_in_line_with_their_number() {
    // `the_time_of_a_layout_grows_in_line_with_the_library` measures the layout. The time of the
    // rooms hides the time of the books.
    let input = |size| Library3d::new(books(size), Tier::Hall);
    ryn_test_rules::cpu::assert_linear("the books of a scene", 2_000, input, |library| {
        let books: Vec<_> = (0..library.len()).map(|s| library.instance(s)).collect();
        (books, library.spine_texts())
    });
}

#[test]
fn a_sign_of_the_grand_hall_is_picked_and_glides_into_its_room() {
    let library = small_hall();
    let sign = &library.layout.signs[0];
    let out = ryn_library3d::layout::facing_vector(sign.facing);
    let origin = sign.position + out * 3.0;
    assert_eq!(
        library.pick(origin, out * -1.0),
        Some(Pick::Sign(sign.place))
    );
    let start = library.entrance();
    let route = library.route_to_place(start.eye, sign.place).unwrap();
    assert!(
        route.transition(start, true).duration() < 1.0,
        "a fade with Reduce Motion"
    );
    assert!(route.transition(start, false).duration() > 1.0);
}

#[test]
fn the_books_of_a_change_of_status_update_in_place() {
    let list = books(40);
    let mut library = Library3d::new(list.clone(), Tier::Nook);
    let mut changed = list.clone();
    changed[12].status = Some(ReadingStatus::CurrentlyReading);
    changed[12].percent_read = Some(10.0);
    let slot = library.slot_of(changed[12].id).unwrap();
    let before = library.instance(slot);
    let updates = library.book_updates(&changed);
    assert_eq!(updates.len(), 1);
    assert_eq!(updates[0].0, slot as u32);
    assert_eq!(updates[0].1, library.instance(slot));
    assert_ne!(updates[0].1.flags, before.flags);
    assert!(library.book_updates(&changed).is_empty());
}

#[test]
fn the_rooms_are_light_mapped_and_metal_glass_and_decals_are_not() {
    use ryn_render3d::MeshLighting;
    for tier in [Tier::Nook, Tier::Home, Tier::Gallery, Tier::Hall] {
        let library = Library3d::new(books(300), tier);
        for light in [Light::Day, Light::Dusk] {
            let Undrawn { scene, names, .. } = scene_of(&library, light);
            assert_eq!(names.len(), scene.materials.len());
            let mut mapped = std::collections::HashSet::new();
            let mut plates = 0;
            for mesh in &scene.meshes {
                let name = names[mesh.material].as_str();
                let m = &scene.materials[mesh.material];
                if ["plaster", "birch", "oak", "floor", "paint"].contains(&name) {
                    assert_eq!(mesh.lighting, MeshLighting::LightMap, "{name}");
                    assert!(mesh.light_map_density > 0.0, "{name}");
                    mapped.insert(name);
                }
                if ["brass", "steel", "bulb"].contains(&name) {
                    assert_eq!(mesh.lighting, MeshLighting::Probes, "{name}");
                }
                if name.starts_with("glass") || m.decal || name == "plate" || name == "plate edge" {
                    assert!(mesh.bake_hidden, "{name}");
                    if name.starts_with("plate") {
                        plates += 1;
                    }
                }
            }
            assert!(
                mapped.contains("plaster") && mapped.contains("birch"),
                "{tier:?}: {mapped:?}"
            );
            assert!(
                plates > 0 || library.layout.labels.is_empty(),
                "{tier:?}: no plates"
            );
            let density = |n: &str| {
                scene
                    .meshes
                    .iter()
                    .filter(|m| names[m.material] == n)
                    .map(|m| m.light_map_density)
                    .fold(0.0f32, f32::max)
            };
            assert!(
                density("birch") >= density("plaster") || tier == Tier::Nook || tier == Tier::Home
            );
            assert_eq!(scene.level_materials.len(), 1);
            assert_eq!(names[scene.level_materials[0]], "plaster");
        }
    }
}

#[test]
fn the_exposure_follows_the_light_level() {
    use ryn_scene3d::exposure;
    assert_eq!(exposure(Light::Day, None), 1.0);
    assert_eq!(exposure(Light::Dusk, None), 1.0);
    assert!((exposure(Light::Day, Some(0.2)) - ryn_scene3d::DAY_KEY / 0.2).abs() < 1e-6);
    let at_the_key = exposure(Light::Dusk, Some(ryn_scene3d::DUSK_KEY));
    assert!(at_the_key > 2.0 && at_the_key < 4.0, "{at_the_key}");
    let ratio = exposure(Light::Dusk, Some(0.001)) / exposure(Light::Dusk, Some(0.01));
    assert!(ratio > 1.5 && ratio < 5.0, "{ratio}");
    assert_eq!(exposure(Light::Day, Some(1e-6)), ryn_scene3d::MAX_EXPOSURE);
    assert_eq!(exposure(Light::Day, Some(1e6)), ryn_scene3d::MIN_EXPOSURE);
}

#[test]
fn the_contact_shadows_on_a_rug_lie_on_the_rug() {
    let library = library(22);
    let Undrawn { scene, names, .. } = scene_of(&library, Light::Day);
    let rugs: Vec<([f32; 4], f32)> = scene
        .meshes
        .iter()
        .filter(|m| names[m.material].starts_with("rug "))
        .map(|m| {
            let mut b = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
            let mut top = f32::MIN;
            for p in &m.positions {
                b = [
                    b[0].min(p[0]),
                    b[1].min(p[2]),
                    b[2].max(p[0]),
                    b[3].max(p[2]),
                ];
                top = top.max(p[1]);
            }
            (b, top)
        })
        .collect();
    assert!(!rugs.is_empty(), "the nook has a rug");
    let mut on_rug = 0;
    for m in scene
        .meshes
        .iter()
        .filter(|m| scene.materials[m.material].decal)
    {
        for p in &m.positions {
            for (b, top) in &rugs {
                let inside = p[0] > b[0] + 0.1
                    && p[0] < b[2] - 0.1
                    && p[2] > b[1] + 0.1
                    && p[2] < b[3] - 0.1;
                if inside && p[1] < top + 0.05 {
                    on_rug += 1;
                    assert!(
                        p[1] > *top,
                        "a decal at {p:?} lies under the top of a rug ({top})"
                    );
                }
            }
        }
    }
    assert!(on_rug > 0, "a piece of furniture stands on the rug");
}

#[test]
fn a_pendant_lights_the_foot_of_each_stair_at_dusk() {
    let hall = hall_of_two_floors();
    let flights = &hall.architecture.flights;
    assert!(!flights.is_empty(), "the grand hall has stairs");
    let dusk = undrawn(&hall, Vec::new(), Light::Dusk).scene;
    for f in flights {
        let x = (f.min.x + f.max.x) / 2.0;
        let z = if f.climbs > 0.0 { f.min.z } else { f.max.z };
        let lit = dusk.lamps.iter().any(|l| {
            let (dx, dz) = (l.position[0] as f64 - x, l.position[2] as f64 - z);
            (dx * dx + dz * dz).sqrt() < 1.6
                && l.position[1] as f64 > f.foot + 1.8
                && (l.position[1] as f64) < f.foot + 3.5
        });
        assert!(lit, "no lamp over the foot of the flight at ({x}, {z})");
    }
}

#[test]
fn what_glows_at_dusk_keeps_its_falloff() {
    for (n, library) in each_tier() {
        let scene = scene_of(&library, Light::Dusk).scene;
        let glows: Vec<_> = scene
            .materials
            .iter()
            .filter(|m| m.view_panorama.is_none() && m.emissive.iter().any(|c| *c > 0.15))
            .collect();
        assert!(!glows.is_empty(), "{n}: nothing glows at dusk");
        for m in glows {
            let pull = m.glow_pull.unwrap_or(f32::MAX);
            assert!(pull <= 10.0, "{n}: a glow without a pull: {:?}", m.emissive);
        }
    }
}

#[test]
fn the_light_map_of_a_hall_keeps_its_detail() {
    use ryn_render3d::MeshLighting;
    use ryn_render3d::light::unwrap::{UnwrapMesh, unwrap};
    for (n, least) in [(10_000, 0.75), (60_000, 0.12)] {
        let scene = scene_of(&library(n), Light::Day).scene;
        let meshes: Vec<_> = (scene.meshes.iter())
            .filter(|m| m.lighting == MeshLighting::LightMap)
            .map(|m| UnwrapMesh {
                positions: &m.positions,
                indices: &m.indices,
                density: m.light_map_density,
            })
            .collect();
        let budget = ryn_scene3d::light_bake(None).max_texels as u64;
        let scale = unwrap(&meshes, budget).scale;
        assert!(scale >= least, "{n}: {scale} of the density");
    }
}

#[test]
fn nothing_that_the_bake_sees_blocks_a_lamp() {
    use ryn_render3d::LampKind as K;
    for (n, library) in each_tier() {
        let scene = scene_of(&library, Light::Dusk).scene;
        assert!(!scene.lamps.is_empty(), "{n}: no lamps at dusk");
        let triangles = Triangles::new(scene.meshes.iter().filter(|m| !m.bake_hidden));
        for lamp in &scene.lamps {
            let o = lamp.position;
            let d = match lamp.kind {
                K::Spot { direction, .. } => direction,
                K::Point => [0.0, -1.0, 0.0],
            };
            if d[1] > 0.0 {
                continue;
            }
            // Off the axis: the stem right under the bulb of a table lamp casts a small shadow onto
            // its own foot, as in a room.
            let rays = [[1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0]].map(|[x, z]| {
                let (s, c) = 0.4f32.sin_cos();
                [x * s, d[1] * c, z * s]
            });
            for (material, [a, b, c]) in triangles.near(o) {
                for h in rays.iter().filter_map(|&r| hit(o, r, a, b, c)) {
                    assert!(
                        h > 0.15,
                        "{n}: material {material} {h:.3} m along the light of the lamp at {o:?}"
                    );
                }
            }
        }
    }
}

type Triangle = (usize, [[f32; 3]; 3]);

/// The triangles by the cells of their corners.
struct Triangles(HashMap<[i32; 3], Vec<Triangle>>);

impl Triangles {
    const CELL: f32 = 0.6;

    fn cell(p: [f32; 3]) -> [i32; 3] {
        p.map(|a| (a / Self::CELL).floor() as i32)
    }

    fn new<'a>(meshes: impl Iterator<Item = &'a Mesh>) -> Triangles {
        let mut cells: HashMap<_, Vec<Triangle>> = HashMap::new();
        for mesh in meshes {
            for t in mesh.indices.chunks(3) {
                let corners = [0, 1, 2].map(|k| mesh.positions[t[k] as usize]);
                let mut of: Vec<_> = corners.map(Self::cell).to_vec();
                of.dedup();
                for cell in of {
                    cells
                        .entry(cell)
                        .or_default()
                        .push((mesh.material, corners));
                }
            }
        }
        Triangles(cells)
    }

    /// Those with a corner less than a cell from `p`, and some more.
    fn near(&self, p: [f32; 3]) -> Vec<Triangle> {
        let [x, y, z] = Self::cell(p);
        let around = |a: i32| a - 1..=a + 1;
        around(x)
            .flat_map(|x| around(y).flat_map(move |y| around(z).map(move |z| [x, y, z])))
            .filter_map(|cell| self.0.get(&cell))
            .flatten()
            .copied()
            .collect()
    }
}

fn hit(o: [f32; 3], d: [f32; 3], a: [f32; 3], b: [f32; 3], c: [f32; 3]) -> Option<f32> {
    let sub = |p: [f32; 3], q: [f32; 3]| [p[0] - q[0], p[1] - q[1], p[2] - q[2]];
    let cross = |p: [f32; 3], q: [f32; 3]| {
        [
            p[1] * q[2] - p[2] * q[1],
            p[2] * q[0] - p[0] * q[2],
            p[0] * q[1] - p[1] * q[0],
        ]
    };
    let dot = |p: [f32; 3], q: [f32; 3]| p[0] * q[0] + p[1] * q[1] + p[2] * q[2];
    let (e1, e2) = (sub(b, a), sub(c, a));
    let p = cross(d, e2);
    let det = dot(e1, p);
    if det.abs() < 1e-9 {
        return None;
    }
    let t0 = sub(o, a);
    let u = dot(t0, p) / det;
    let q = cross(t0, e1);
    let v = dot(d, q) / det;
    let t = dot(e2, q) / det;
    (u >= 0.0 && v >= 0.0 && u + v <= 1.0 && t > 0.0).then_some(t)
}
