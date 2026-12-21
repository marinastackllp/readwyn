use super::*;

#[test]
fn halving_averages_blocks_of_four() {
    let img = Rgba {
        width: 2,
        height: 2,
        data: vec![
            0, 0, 0, 255, 100, 100, 100, 255, 200, 200, 200, 255, 100, 100, 100, 255,
        ],
    };
    let h = halve(&img);
    assert_eq!((h.width, h.height), (1, 1));
    assert_eq!(h.data, vec![100, 100, 100, 255]);
}

#[test]
fn strips_put_several_veneers_side_by_side_in_one_tone() {
    let solid = |c: [u8; 3]| Texture {
        compressed: None,
        width: 30,
        height: 2,
        rgba: (0..60).flat_map(|_| [c[0], c[1], c[2], 255]).collect(),
        color_space: ColorSpace::Srgb,
    };
    let (a, b, c) = (
        solid([100, 100, 100]),
        solid([200, 60, 60]),
        solid([100, 100, 100]),
    );
    let out = strips(&a, &[b, c], &Kind::Color);
    let px = |x: usize| [out[x * 4], out[x * 4 + 1], out[x * 4 + 2]];
    // The first strip is the first image; the middle strip keeps a quarter of its tone.
    assert_eq!(px(2), [100, 100, 100]);
    let mid = px(15);
    assert!(
        mid[0] > 100 && mid[0] < 160 && mid[1] < 100 && mid[1] > 70,
        "{mid:?}"
    );
    assert_ne!(px(10), px(2));
    assert_eq!(px(27), [100, 100, 100]);
}

#[test]
fn strips_of_turned_photos_and_of_roughness_take_the_tone_of_the_first() {
    let solid = |c: [u8; 3]| Texture {
        compressed: None,
        width: 30,
        height: 2,
        rgba: (0..60).flat_map(|_| [c[0], c[1], c[2], 255]).collect(),
        color_space: ColorSpace::Linear,
    };
    let mid = |out: Vec<u8>| [out[15 * 4], out[15 * 4 + 1], out[15 * 4 + 2]];
    let turned = Kind::Turned(Box::new(Kind::Color));
    let a = solid([100, 100, 100]);
    let out = strips(
        &a,
        &[solid([200, 200, 200]), solid([100, 100, 100])],
        &turned,
    );
    assert!(mid(out)[0] < 115, "turned colour");
    let a = solid([255, 180, 0]);
    let out = strips(
        &a,
        &[solid([255, 100, 0]), solid([255, 180, 0])],
        &Kind::Roughness,
    );
    let m = mid(out);
    assert!(m[1] > 170 && m[0] == 255 && m[2] == 0, "{m:?}");
    let a = solid([128, 128, 255]);
    let out = strips(
        &a,
        &[solid([150, 110, 240]), solid([128, 128, 255])],
        &Kind::Linear,
    );
    assert_eq!(mid(out), [150, 110, 240]);
}

#[test]
fn strips_even_out_the_broad_tone_of_a_photo_and_keep_its_grain() {
    let (w, h) = (64usize, 64usize);
    let rgba = (0..w * h)
        .flat_map(|i| {
            let x = i % w;
            let v = if x < w / 2 { 60 } else { 180 } + if x % 2 == 0 { 10 } else { 0 };
            [v as u8, v as u8, v as u8, 255]
        })
        .collect();
    let photo = Texture {
        compressed: None,
        width: w as u32,
        height: h as u32,
        rgba,
        color_space: ColorSpace::Srgb,
    };
    let out = strips(&photo, &[], &Kind::Color);
    let mean = |xs: std::ops::Range<usize>| {
        let n = xs.len() as f64;
        xs.map(|x| out[(20 * w + x) * 4] as f64).sum::<f64>() / n
    };
    let (left, right) = (mean(6..26), mean(38..58));
    assert!(right - left < 50.0, "left {left}, right {right}");
    let grain = |x: usize| out[(20 * w + x) * 4] as f64 - out[(20 * w + x + 1) * 4] as f64;
    assert!(
        grain(10) > 4.0 && grain(50) > 4.0,
        "{} {}",
        grain(10),
        grain(50)
    );
}

#[test]
fn a_turned_image_runs_its_grain_up_and_turns_its_normals() {
    // 2 × 1: a red texel left of a green one. Turned a quarter, the left texel goes to
    // the bottom.
    let img = Rgba {
        width: 2,
        height: 1,
        data: vec![255, 0, 0, 255, 0, 255, 0, 255],
    };
    let t = turned(img, false);
    assert_eq!((t.width, t.height), (1, 2));
    assert_eq!(t.data, vec![0, 255, 0, 255, 255, 0, 0, 255]);
    let n = Rgba {
        width: 1,
        height: 1,
        data: vec![255, 128, 128, 255],
    };
    assert_eq!(turned(n, true).data, vec![127, 255, 128, 255]);
}

#[test]
fn a_missing_file_gives_a_neutral_texture_of_its_kind() {
    let mut t = Textures::default();
    let a = t.file("/nowhere/a.jpg", Kind::Linear, 512);
    let b = t.file("/nowhere/a.jpg", Kind::Linear, 512);
    assert_eq!(a, b);
    let c = t.file("/nowhere/a.jpg", Kind::Roughness, 512);
    assert_ne!(a, c);
    let out = t.finish();
    assert_eq!(out[a].rgba, vec![128, 128, 255, 255]);
    assert_eq!(out[c].rgba, vec![255, 255, 0, 255]);
}

#[test]
fn a_roughness_image_of_a_metal_keeps_the_metalness_of_its_material() {
    let dir = std::env::temp_dir().join(format!("ryn-scene3d-metal-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("rough.png");
    image::GrayImage::from_raw(2, 1, vec![40, 200])
        .unwrap()
        .save(&path)
        .unwrap();
    let t = decode(&path, &Kind::MetalRoughness, 512).unwrap();
    std::fs::remove_dir_all(&dir).ok();
    // Occlusion 1, the roughness of the photo, and metalness 1: the factor of the
    // material (1 for brass) is its metalness.
    assert_eq!(t.rgba, vec![255, 40, 255, 255, 255, 200, 255, 255]);
    let mut textures = Textures::default();
    let missing = textures.file("/nowhere/a.jpg", Kind::MetalRoughness, 512);
    assert_eq!(textures.finish()[missing].rgba, vec![255, 255, 255, 255]);
}

#[test]
fn a_packed_file_has_the_same_name_under_every_root() {
    let name = |root: &str| {
        let root = Path::new(root);
        let path = root.join("models/jug/jug_arm_1k.jpg");
        let kind = Kind::Orm {
            occlusion: Some(path.clone()),
        };
        packed_path(root, &path, &kind, 1024)
            .file_name()
            .unwrap()
            .to_owned()
    };
    assert_eq!(
        name("/checkout/.tools/library3d"),
        name("/App/Resources/library3d")
    );
}

/// The download of the assets (`docs/library/3d.md`, "Assets"): the files that a scene
/// needs, relative to the root. macOS reads the packed textures; Linux reads the sources.
#[test]
fn the_needed_files_are_the_packed_textures_or_the_sources_and_the_models() {
    let dir = tempfile::tempdir().expect("temp");
    let root = dir.path();
    std::fs::create_dir_all(root.join("models/jug")).expect("folder");
    std::fs::write(
        root.join("models/jug/jug_1k.gltf"),
        r#"{"buffers":[{"uri":"jug.bin","byteLength":4}]}"#,
    )
    .expect("gltf");
    let wood = root.join("textures/oak/oak_diff_2k.jpg");
    let ash = root.join("textures/ash/ash_diff_2k.jpg");
    let arm = root.join("models/jug/textures/jug_arm_1k.jpg");
    let ao = root.join("models/jug/textures/jug_ao_1k.jpg");
    let strips = Kind::Strips {
        inner: Box::new(Kind::Turned(Box::new(Kind::Color))),
        more: vec![(ash.clone(), Kind::Turned(Box::new(Kind::Color)))],
    };
    let textures = vec![
        (wood.clone(), strips.clone(), 2048),
        (
            arm.clone(),
            Kind::Orm {
                occlusion: Some(ao.clone()),
            },
            512,
        ),
    ];
    let models = vec!["jug".to_owned()];

    let sources = needed_files(root, &textures, &models, false).expect("sources");
    let expected: Vec<&str> = vec![
        "models/jug/jug.bin",
        "models/jug/jug_1k.gltf",
        "models/jug/textures/jug_ao_1k.jpg",
        "models/jug/textures/jug_arm_1k.jpg",
        "textures/ash/ash_diff_2k.jpg",
        "textures/oak/oak_diff_2k.jpg",
    ];
    assert_eq!(
        sources.iter().map(String::as_str).collect::<Vec<_>>(),
        expected
    );

    let packed = needed_files(root, &textures, &models, true).expect("packed");
    let name = |path: &Path, kind: &Kind, max| {
        ryn_parse::path::slash_path(
            packed_path(root, path, kind, max)
                .strip_prefix(root)
                .expect("under the root"),
        )
    };
    let mut expected = vec![
        "models/jug/jug.bin".to_owned(),
        "models/jug/jug_1k.gltf".to_owned(),
        name(&wood, &strips, 2048),
        name(
            &arm,
            &Kind::Orm {
                occlusion: Some(ao),
            },
            512,
        ),
    ];
    expected.sort();
    assert_eq!(packed.into_iter().collect::<Vec<_>>(), expected);
}

#[test]
fn a_model_that_is_missing_is_an_error_that_names_it() {
    let dir = tempfile::tempdir().expect("temp");
    let error = needed_files(dir.path(), &[], &["vase".to_owned()], true).unwrap_err();
    assert!(error.contains("vase"), "{error}");
}

/// A packed texture of an earlier run stays valid: its name is the 64-bit FNV-1a of
/// `<PACK_VERSION>|<relative path>|<kind>|<max>`.
#[test]
fn the_name_of_a_packed_texture_is_the_fnv1a_of_its_key() {
    let root = Path::new("/assets");
    assert_eq!(PACK_VERSION, 3);
    assert_eq!(
        packed_path(root, &root.join("books/a.png"), &Kind::Color, 512),
        root.join("packed/a75aa342e62a87aa.rwt")
    );
}
