use super::*;

#[test]
fn a_metal_reflects_little_diffuse_light_in_the_bake() {
    let scene = Scene {
        materials: vec![
            crate::Material {
                base_color: [0.9, 0.7, 0.4],
                metalness: 1.0,
                ..crate::Material::default()
            },
            crate::Material {
                base_color: [0.9, 0.7, 0.4],
                ..crate::Material::default()
            },
        ],
        ..Scene::default()
    };
    let input = BakeInput::from_scene(&scene, LightBake::default());
    assert!(
        input.materials[0].albedo[0] < 0.3,
        "{:?}",
        input.materials[0].albedo
    );
    assert!((input.materials[1].albedo[0] - 0.9).abs() < 1e-6);
}

#[test]
fn half_floats_round_trip() {
    for v in [0.0f32, 1.0, -2.5, 0.333, 1e-5, 65504.0, 0.1, 7.25, -1.0] {
        let back = f16_to_f32(f32_to_f16(v));
        assert!((back - v).abs() <= v.abs() * 1e-3 + 1e-7, "{v} -> {back}");
    }
    assert_eq!(f32_to_f16(1.0), 0x3c00);
    assert_eq!(f32_to_f16(-2.0), 0xc000);
}

#[test]
fn the_light_of_a_book_mixes_with_its_neighbours_on_the_shelf() {
    let book = |x: f32, y: f32| BookInstance {
        position: [x, y, 0.0],
        size: [0.03, 0.22, 0.16],
        ..BookInstance::default()
    };
    let books = [
        book(0.0, 1.0),
        book(0.032, 1.0),
        book(0.064, 1.0),
        book(0.032, 1.3),
    ];
    let mut samples = vec![[0.0f32; 4]; books.len() * BOOK_SAMPLES];
    for (i, v) in [1.0f32, 0.0, 1.0, 0.0].into_iter().enumerate() {
        for s in &mut samples[i * BOOK_SAMPLES..(i + 1) * BOOK_SAMPLES] {
            *s = [v, v, v, v];
        }
    }
    smooth_book_samples(&books, &mut samples);
    let at = |i: usize| samples[i * BOOK_SAMPLES][0];
    assert!((at(1) - 0.5).abs() < 1e-5, "the middle book: {}", at(1));
    assert!(at(0) > 0.6 && at(0) < 0.9, "the first book: {}", at(0));
    assert_eq!(at(3), 0.0);
}

fn bake_of_every_input() -> BakeInput {
    let lamp = |kind| Lamp {
        position: [0.0, 2.0, 0.0],
        color: [1.0; 3],
        intensity: 2.0,
        range: 4.0,
        kind,
    };
    let scene = Scene {
        meshes: vec![Mesh::cuboid([0.0; 3], [1.0; 3], 0)],
        materials: vec![crate::Material::default()],
        books: vec![BookInstance::default()],
        sun: Some(Sun {
            direction: [0.0, 1.0, 0.0],
            color: [1.0; 3],
            intensity: 3.0,
            shadow: None,
        }),
        lamps: vec![
            lamp(crate::LampKind::Point),
            lamp(crate::LampKind::Spot {
                direction: [0.0, -1.0, 0.0],
                inner_angle: 0.3,
                outer_angle: 0.4,
            }),
        ],
        sky: Some(crate::Sky {
            zenith: [0.1; 3],
            horizon: [0.2; 3],
            ground: [0.3; 3],
        }),
        interior: vec![([0.0; 3], [1.0; 3])],
        level_materials: vec![0],
        ..Scene::default()
    };
    BakeInput::from_scene(&scene, LightBake::default())
}

fn spot(input: &mut BakeInput) -> (&mut [f32; 3], &mut f32, &mut f32) {
    match &mut input.lamps[1].kind {
        crate::LampKind::Spot {
            direction,
            inner_angle,
            outer_angle,
        } => (direction, inner_angle, outer_angle),
        crate::LampKind::Point => unreachable!("the second lamp is a spot"),
    }
}

#[test]
fn the_light_of_another_scene_does_not_come_from_the_cache() {
    type Change = (&'static str, fn(&mut BakeInput));
    let changes: [Change; 45] = [
        ("texels_per_metre", |i| i.config.texels_per_metre += 1.0),
        ("sun_radius", |i| i.config.sun_radius += 0.01),
        ("lamp_radius", |i| i.config.lamp_radius += 0.01),
        ("probe_spacing", |i| i.config.probe_spacing += 0.1),
        ("indirect", |i| i.config.indirect += 0.1),
        ("max_texels", |i| i.config.max_texels += 1),
        ("samples", |i| i.config.samples += 1),
        ("bounces", |i| i.config.bounces += 1),
        ("shadow_samples", |i| i.config.shadow_samples += 1),
        ("denoise_steps", |i| i.config.denoise_steps += 1),
        ("a vertex", |i| i.meshes[0].positions[0][0] += 0.01),
        ("an index", |i| i.meshes[0].indices.swap(0, 1)),
        ("the material of a mesh", |i| i.meshes[0].material = 1),
        ("the lighting of a mesh", |i| {
            i.meshes[0].lighting = MeshLighting::Probes;
        }),
        ("a hidden mesh", |i| i.meshes[0].bake_hidden = true),
        ("the density of a mesh", |i| {
            i.meshes[0].light_map_density += 1.0;
        }),
        ("one more mesh", |i| i.meshes.push(Mesh::default())),
        ("the albedo", |i| i.materials[0].albedo[1] += 0.1),
        ("the glow", |i| i.materials[0].emissive[2] += 0.1),
        ("double_sided", |i| i.materials[0].double_sided ^= true),
        ("own_light_map", |i| i.materials[0].own_light_map ^= true),
        ("a decal", |i| i.materials[0].decal ^= true),
        ("the place of a book", |i| i.books[0].position[0] += 0.01),
        ("the turn of a book", |i| i.books[0].rotation[1] += 0.01),
        ("the size of a book", |i| i.books[0].size[2] += 0.01),
        ("the colour of a book", |i| i.books[0].color[0] += 0.1),
        ("no book", |i| i.books.clear()),
        ("the direction of the sun", |i| {
            i.sun.as_mut().unwrap().direction[0] += 0.1;
        }),
        ("the colour of the sun", |i| {
            i.sun.as_mut().unwrap().color[0] -= 0.1;
        }),
        ("the intensity of the sun", |i| {
            i.sun.as_mut().unwrap().intensity += 0.1;
        }),
        ("no sun", |i| i.sun = None),
        ("the place of a lamp", |i| i.lamps[0].position[1] += 0.1),
        ("the colour of a lamp", |i| i.lamps[0].color[2] -= 0.1),
        ("the intensity of a lamp", |i| i.lamps[0].intensity += 0.1),
        ("the range of a lamp", |i| i.lamps[0].range += 0.1),
        ("the direction of a spot", |i| spot(i).0[0] += 0.1),
        ("the inner angle of a spot", |i| *spot(i).1 += 0.01),
        ("the outer angle of a spot", |i| *spot(i).2 += 0.01),
        ("the background", |i| i.sky[0] += 0.1),
        ("the zenith", |i| {
            i.sky_gradient.as_mut().unwrap().zenith[0] += 0.1;
        }),
        ("the horizon", |i| {
            i.sky_gradient.as_mut().unwrap().horizon[0] += 0.1;
        }),
        ("the ground", |i| {
            i.sky_gradient.as_mut().unwrap().ground[0] += 0.1;
        }),
        ("the materials of the level", |i| i.level_materials[0] = 1),
        ("the start of a room", |i| i.interior[0].0[0] -= 0.1),
        ("the end of a room", |i| i.interior[0].1[0] += 0.1),
    ];
    let key = bake_of_every_input().hash();
    assert_eq!(key, bake_of_every_input().hash(), "the same scene");
    let mut keys = std::collections::HashMap::from([(key, "the scene")]);
    for (name, change) in changes {
        let mut input = bake_of_every_input();
        change(&mut input);
        let same = keys.insert(input.hash(), name);
        assert_eq!(same, None, "the key does not follow {name}");
    }
}

#[test]
fn baked_data_round_trips_through_its_file() {
    let data = BakedData {
        width: 2,
        height: 1,
        atlas: (0..8).collect(),
        books: vec![1, 2, 3, 4],
        probes: ProbeLayout {
            origin: [1.0, 2.0, 3.0],
            spacing: 0.5,
            dims: [1, 1, 1],
        },
        probe_data: vec![9; 24],
        level: 0.25,
        contacts: vec![7],
        room_levels: vec![0.5, 0.125],
    };
    let dir = std::env::temp_dir().join(format!("ryn-light-test-{}", std::process::id()));
    let path = cache_path(&dir, 42);
    data.save(&path).unwrap();
    assert_eq!(BakedData::load(&path), Some(data));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_failed_save_leaves_no_other_file_in_the_cache() {
    let dir = std::env::temp_dir().join(format!("ryn-light-failed-save-{}", std::process::id()));
    let path = cache_path(&dir, 42);
    std::fs::create_dir_all(&path).unwrap();
    std::fs::write(path.join("a"), b"x").unwrap();
    let saved = BakedData::default().save(&path);
    let left: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    let _ = std::fs::remove_dir_all(dir);
    assert!(saved.is_err());
    assert_eq!(left, [path]);
}
