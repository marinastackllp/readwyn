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

#[test]
fn the_hash_follows_the_scene() {
    let scene = Scene {
        meshes: vec![Mesh::cuboid([0.0; 3], [1.0; 3], 0)],
        materials: vec![crate::Material::default()],
        ..Scene::default()
    };
    let a = BakeInput::from_scene(&scene, LightBake::default()).hash();
    assert_eq!(
        a,
        BakeInput::from_scene(&scene, LightBake::default()).hash()
    );
    let mut moved = scene.clone();
    moved.meshes[0].positions[0][0] += 0.01;
    assert_ne!(
        a,
        BakeInput::from_scene(&moved, LightBake::default()).hash()
    );
    let mut lit = scene.clone();
    lit.background = [1.0, 0.0, 0.0];
    assert_ne!(a, BakeInput::from_scene(&lit, LightBake::default()).hash());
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
