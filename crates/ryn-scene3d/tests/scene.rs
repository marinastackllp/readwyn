//! The scene of the 3D library on the layout of `ryn-library3d`: every book has one
//! instance at its place, with its marker; the crosshair picks the book that it is on; a
//! book taken out ends in the hand with its cover toward the user; day and dusk.

use ryn_api::{BookId, Genre, Library3dBook, ReadingStatus, Rgb, SeriesRef};
use ryn_library3d::Tier;
use ryn_library3d::layout::{BayRole, LampKind, Pick, RoomKind, Spot};
use ryn_library3d::movement::{EYE, Pose, Vec3};
use ryn_render3d::Marker;
use ryn_scene3d::{HOLD, Library3d, Light, TAKE_OUT_TIME, hold_pose, quat_rotate};

const GENRES: [Genre; 8] = [
    Genre::LiteraryFiction,
    Genre::MysteryThriller,
    Genre::ScienceFiction,
    Genre::Fantasy,
    Genre::YoungAdult,
    Genre::Poetry,
    Genre::History,
    Genre::Other,
];

fn books(n: usize) -> Vec<Library3dBook> {
    (0..n)
        .map(|i| {
            let surname = format!("Author{:03}", (i * 7) % 211);
            Library3dBook {
                language: None,
                spine_ratio: None,
                id: BookId(i as u64 + 1),
                title: format!("Book {i}"),
                authors: vec![format!("Anna {surname}")],
                surname,
                series: (i % 5 == 0).then(|| SeriesRef {
                    name: format!("Series {}", i % 13),
                    index: (i % 4 + 1) as f64,
                }),
                year: Some(1950 + (i % 70) as i32),
                pages: if i % 9 == 0 {
                    None
                } else {
                    Some(120 + ((i * 37) % 600) as u32)
                },
                genre: GENRES[(i * 3) % GENRES.len()],
                genre_chosen: false,
                has_cover: i % 4 != 0,
                cover_color: (i % 4 != 0).then(|| Rgb((i * 40 % 256) as u8, 90, 60)),
                readable: true,
                status: None,
                percent_read: None,
            }
        })
        .collect()
}

fn v(a: [f32; 3]) -> Vec3 {
    Vec3::new(a[0] as f64, a[1] as f64, a[2] as f64)
}

#[test]
fn every_book_has_one_instance_at_its_place_in_the_layout() {
    for (count, tier) in [
        (22, Tier::Nook),
        (600, Tier::Home),
        (3_000, Tier::Gallery),
        (10_000, Tier::Hall),
    ] {
        let library = Library3d::new(books(count), tier);
        assert_eq!(library.tier, tier);
        let scene = library.scene(Light::Day);
        assert_eq!(scene.books.len(), count, "{tier:?}");
        assert!(!scene.meshes.is_empty());
        for slot in [0, count / 2, count - 1] {
            let t = library.layout.book_transform(slot);
            let i = &scene.books[slot];
            assert!(v(i.position).distance(t.centre) < 1e-4, "{tier:?} {slot}");
            let q = i.rotation.map(|x| x as f64);
            assert!(quat_rotate(q, Vec3::new(0.0, 0.0, 1.0)).dot(t.normal) > 0.999);
            assert!(quat_rotate(q, Vec3::new(0.0, 1.0, 0.0)).dot(t.up) > 0.999);
        }
    }
}

#[test]
fn the_crosshair_picks_the_book_that_it_is_on() {
    let library = Library3d::new(books(600), Tier::Home);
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
    let library = Library3d::new(books(3_000), Tier::Gallery);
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
    let library = Library3d::new(books(600), Tier::Home);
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

#[test]
fn the_light_of_the_scheme_is_day_or_dusk() {
    let library = Library3d::new(books(600), Tier::Home);
    let day = library.scene(Light::Day);
    assert!(day.sun.is_some());
    assert!(day.lamps.is_empty());
    let dusk = library.scene(Light::Dusk);
    assert!(dusk.sun.is_none());
    // Every lamp of the layout (a floor lamp sends light down and up: two lamps), the
    // picture lights over the prints on the walls, a shelf light over each bay (three spots
    // along its bar), and a pendant over the middle of the room: the bake lights the room with all of them, and
    // each frame adds the highlights of the nearest.
    assert!(!dusk.lamps.is_empty());
    let prints = library
        .layout
        .objects
        .iter()
        .filter(|o| o.spot == Spot::Wall && o.size.x >= 0.3)
        .count();
    let lamps = &library.layout.architecture.lamps;
    let floor_lamps = lamps.iter().filter(|l| l.kind == LampKind::Floor).count();
    let home_bays = library
        .layout
        .bays
        .iter()
        .filter(|b| matches!(b.role, BayRole::Home(_)))
        .count();
    assert_eq!(home_bays, 6);
    let bays = library.layout.bays.len();
    assert_eq!(
        dusk.lamps.len(),
        lamps.len() + floor_lamps + prints + 3 * bays + 1
    );
    assert!(dusk.background[2] > dusk.background[0] * 3.0);
    assert_eq!(library.spine_texts().len(), 600);
}

#[test]
fn the_hall_has_pendants_along_its_middle_at_dusk() {
    let library = Library3d::new(books(10_000), Tier::for_count(10_000));
    let layout = &library.layout;
    let prints = layout
        .objects
        .iter()
        .filter(|o| o.spot == Spot::Wall && o.size.x >= 0.3)
        .count();
    let floor_lamps = layout
        .architecture
        .lamps
        .iter()
        .filter(|l| l.kind == LampKind::Floor)
        .count();
    let dusk = library.scene(Light::Dusk);
    // The pendants that the builder adds: the lamps less those of the layout, the up light of
    // each floor lamp, the picture lights, and the three spots of the shelf light of each bay.
    let added = dusk.lamps.len()
        - layout.architecture.lamps.len()
        - floor_lamps
        - prints
        - 3 * layout.bays.len();
    let hall = layout
        .architecture
        .rooms
        .iter()
        .find(|r| r.kind == RoomKind::Hall)
        .expect("a hall");
    let long = (hall.max.x - hall.min.x).max(hall.max.z - hall.min.z);
    assert!(added >= 2 && added as f64 <= long / 4.0, "{added} pendants");
}

#[test]
fn the_corners_of_a_room_darken() {
    let library = Library3d::new(books(22), Tier::Nook);
    let scene = library.scene(Light::Day);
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

/// The layout, the search index, and the scene of 10,000 books stay in their budget of CPU
/// time: a step that grows with the square of the books takes many times that
/// (`docs/library/3d.md`).
#[test]
fn ten_thousand_books_build_quickly() {
    let list = books(10_000);
    // The CPU time of the process (`ryn_test_rules::cpu`), with the threads of the work: it
    // took 12 s in a debug build under nextest on 2026-12-18, so the budget is about ten
    // times that. The clock measured the load of the server too.
    let (scene, texts) = ryn_test_rules::cpu::within(
        std::time::Duration::from_secs(120),
        "the layout, the search index, and the scene of 10,000 books",
        move || {
            let library = Library3d::new(list, Tier::Hall);
            (
                library.scene(Light::Day).books.len(),
                library.spine_texts().len(),
            )
        },
    );
    assert_eq!(scene, 10_000);
    assert_eq!(texts, 10_000);
}

#[test]
fn a_sign_of_the_grand_hall_is_picked_and_glides_into_its_room() {
    let library = Library3d::new(books(10_000), Tier::Hall);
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

/// The changes of a status after the reader go to the renderer in place
/// (`Renderer::update_books`): the instance of each changed slot, nothing else.
#[test]
fn the_books_of_a_change_of_status_update_in_place() {
    let list = books(40);
    let mut library = Library3d::new(list.clone(), Tier::Nook);
    let scene = library.scene(Light::Day);
    let mut changed = list.clone();
    changed[12].status = Some(ReadingStatus::CurrentlyReading);
    changed[12].percent_read = Some(10.0);
    let slot = library.slot_of(changed[12].id).unwrap();
    let updates = library.book_updates(&changed);
    assert_eq!(updates.len(), 1);
    assert_eq!(updates[0].0, slot as u32);
    assert_eq!(updates[0].1, library.instance(slot));
    assert_ne!(updates[0].1.flags, scene.books[slot].flags);
    assert!(library.book_updates(&changed).is_empty());
}

/// The rooms, the bays, the furniture, and the objects on the shelves get a light map; the
/// brass, the bulbs, the steel bookends, and the glass take the probes or no baked light; the
/// glass, the contact shadows, and the brass plates on the walls are hidden from the bake (`docs/library/3d.md`, "The
/// light").
#[test]
fn the_rooms_are_light_mapped_and_metal_glass_and_decals_are_not() {
    use ryn_render3d::MeshLighting;
    use ryn_scene3d::build::scene_with_names;
    for tier in [Tier::Nook, Tier::Home, Tier::Gallery, Tier::Hall] {
        let library = Library3d::new(books(300), tier);
        for light in [Light::Day, Light::Dusk] {
            let books = (0..library.len()).map(|s| library.instance(s)).collect();
            let (scene, names) = scene_with_names(&library.layout, books, light);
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
                // The glass, the decals, and the thin brass plates on the walls (in the light
                // map of the wall behind a plate, it made a warm glow around its edges).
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
            // The bays carry the contact shadows of the books: their map is finer than the
            // map of the walls of a large room.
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

/// The exposure follows the light level of the bake, as a camera exposes for the walls
/// (`ryn_scene3d::exposure`); dusk is darker, and its exposure follows the level only
/// in part: the lamps have a fixed brightness, so a dark hall stays darker than a small room
/// that its lamps fill with light.
#[test]
fn the_exposure_follows_the_light_level() {
    use ryn_scene3d::{DUSK_EXPOSURE, DUSK_KEY, DUSK_LEVEL_WEIGHT, exposure};
    assert_eq!(exposure(Light::Day, None), 1.0);
    assert_eq!(exposure(Light::Dusk, None), 1.0);
    assert!((exposure(Light::Day, Some(0.2)) - ryn_scene3d::DAY_KEY / 0.2).abs() < 1e-6);
    let dusk = |level: f32| {
        (DUSK_KEY / level).powf(DUSK_LEVEL_WEIGHT) * DUSK_EXPOSURE.powf(1.0 - DUSK_LEVEL_WEIGHT)
    };
    for level in [0.001, 0.01, 0.04] {
        assert!((exposure(Light::Dusk, Some(level)) / dusk(level) - 1.0).abs() < 1e-4);
    }
    let ratio = exposure(Light::Dusk, Some(0.001)) / exposure(Light::Dusk, Some(0.01));
    assert!(ratio > 1.5 && ratio < 5.0, "{ratio}");
    assert_eq!(exposure(Light::Day, Some(1e-6)), ryn_scene3d::MAX_EXPOSURE);
    assert_eq!(exposure(Light::Day, Some(1e6)), ryn_scene3d::MIN_EXPOSURE);
}

/// The contact shadow of a piece of furniture on a rug lies on the top of the rug, not under
/// it: a decal 1.5 mm over the floor is hidden by a rug of 1 cm.
#[test]
fn the_contact_shadows_on_a_rug_lie_on_the_rug() {
    use ryn_scene3d::build::scene_with_names;
    let library = Library3d::new(books(22), Tier::Nook);
    let (scene, names) = scene_with_names(&library.layout, Vec::new(), Light::Day);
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

/// At dusk a pendant hangs over the foot of each flight of stairs: the foot of a stair was
/// the darkest place of the grand hall.
#[test]
fn a_pendant_lights_the_foot_of_each_stair_at_dusk() {
    let library = Library3d::new(books(60_000), Tier::for_count(60_000));
    let flights = &library.layout.architecture.flights;
    assert!(!flights.is_empty(), "the grand hall has stairs");
    let dusk = library.scene(Light::Dusk);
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

/// The metering lifts the exposure of a dark room by some stops, and each shade, bulb, and
/// globe burnt out to a flat white disc. Each material that glows at dusk has a pull.
#[test]
fn what_glows_at_dusk_keeps_its_falloff() {
    for n in [22, 600, 3_000, 10_000] {
        let scene = Library3d::new(books(n), Tier::for_count(n)).scene(Light::Dusk);
        let glows: Vec<_> = scene
            .materials
            .iter()
            // Brighter than the panes of the windows without the photos.
            .filter(|m| m.view_panorama.is_none() && m.emissive.iter().any(|c| *c > 0.15))
            .collect();
        assert!(!glows.is_empty(), "{n}: nothing glows at dusk");
        for m in glows {
            let pull = m.glow_pull.unwrap_or(f32::MAX);
            assert!(pull <= 10.0, "{n}: a glow without a pull: {:?}", m.emissive);
        }
    }
}

/// All light maps share one budget of texels. The faces that nobody sees and the small things
/// of a large library took so many charts that the light of the walls was a blur, and in a
/// hall of 60,000 books the charts did not fit: whole walls were black.
#[test]
fn the_light_map_of_a_hall_keeps_its_detail() {
    use ryn_render3d::MeshLighting;
    use ryn_render3d::light::unwrap::{UnwrapMesh, unwrap};
    for (n, least) in [(10_000, 0.75), (60_000, 0.12)] {
        let scene = Library3d::new(books(n), Tier::for_count(n)).scene(Light::Day);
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

/// The bake traces the light of each lamp from its place. A bulb around that place, the
/// glow disc under a shade, or an opal globe blocked the light of its own lamp in the bake:
/// the floor lamps lit nothing under them, and the globes lit nothing at all. A ray from
/// each lamp down along its cone leaves 0.15 m without meeting a surface that the bake sees.
#[test]
fn nothing_that_the_bake_sees_blocks_a_lamp() {
    use ryn_render3d::LampKind as K;
    for n in [22, 600, 3_000] {
        let library = Library3d::new(books(n), Tier::for_count(n));
        let scene = library.scene(Light::Dusk);
        assert!(!scene.lamps.is_empty(), "{n}: no lamps at dusk");
        for lamp in &scene.lamps {
            let o = lamp.position;
            let d = match lamp.kind {
                K::Spot { direction, .. } => direction,
                K::Point => [0.0, -1.0, 0.0],
            };
            // The light up through the open top of a shade: a closed shade (a brass dome)
            // keeps it in, as it does in a room.
            if d[1] > 0.0 {
                continue;
            }
            // Four rays 0.4 rad off the axis of the lamp: the stem of a table lamp right
            // under its bulb casts a small shadow onto its own foot, as in a room.
            let rays = [[1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0]].map(|[x, z]| {
                let (s, c) = 0.4f32.sin_cos();
                [x * s, d[1] * c, z * s]
            });
            for mesh in scene.meshes.iter().filter(|m| !m.bake_hidden) {
                for t in mesh.indices.chunks(3) {
                    let [a, b, c] = [0, 1, 2].map(|k| mesh.positions[t[k] as usize]);
                    let near = |p: [f32; 3]| (0..3).all(|i| (p[i] - o[i]).abs() < 0.6);
                    if !(near(a) || near(b) || near(c)) {
                        continue;
                    }
                    for h in rays.iter().filter_map(|&r| hit(o, r, a, b, c)) {
                        assert!(
                            h > 0.15,
                            "{n}: material {} {h:.3} m along the light of the lamp at {o:?}",
                            mesh.material
                        );
                    }
                }
            }
        }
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
