//! A test binary of its own: the choice of the assets and the record hold for the whole process.

use std::path::Path;

use parking_lot::Mutex;
use ryn_library3d::Tier;
use ryn_library3d::materials::MaterialSet;
use ryn_scene3d::build::placements;
use ryn_scene3d::{Light, assets};

#[path = "support/material_libraries.rs"]
mod support;

static RECORD: Mutex<()> = Mutex::new(());

fn write_model_stubs(folder: &Path) {
    let stubs: serde_json::Map<String, serde_json::Value> =
        serde_json::from_str(include_str!("fixtures/model_stubs.json")).expect("the stubs");
    let corners = [[0f32; 3], [1.0; 3], [1.0; 3]];
    let corners: Vec<u8> = corners
        .as_flattened()
        .iter()
        .flat_map(|v| v.to_le_bytes())
        .collect();
    for (name, gltf) in stubs {
        let dir = folder.join("models").join(&name);
        std::fs::create_dir_all(&dir).expect("the folder of a model");
        std::fs::write(dir.join(format!("{name}_1k.gltf")), gltf.to_string()).expect("the model");
        std::fs::write(dir.join("stub.bin"), &corners).expect("the buffer");
    }
}

fn assert_the_download_has_each_file(tier: Tier) {
    let _record = RECORD.lock();
    let folder = tempfile::tempdir().expect("temp");
    write_model_stubs(folder.path());
    assets::use_folder(Some(folder.path().to_path_buf()));
    assets::record();
    assets::clear_recorded();
    for (i, library) in support::libraries(tier).enumerate() {
        placements(&library.layout, Light::Day);
        // Of the files, only the view of the windows depends on the light.
        if i == 0 {
            placements(&library.layout, Light::Dusk);
        }
    }
    let models = assets::recorded_models();
    let textures = assets::recorded();
    assert!(!models.is_empty() && !textures.is_empty());
    for name in &models {
        assert!(assets::model(name).is_some(), "no stub of the model {name}");
    }
    for (set, packed) in [(MaterialSet::Mac, true), (MaterialSet::Linux, false)] {
        let missing: Vec<&String> = models
            .iter()
            .filter(|name| {
                let folder = format!("models/{name}/");
                let gltf = format!("{folder}{name}_1k.gltf");
                !set.tier_files(tier).any(|file| file.path == gltf)
                    || set
                        .files()
                        .iter()
                        .any(|file| file.path.starts_with(&folder) && !file.used_by(tier))
            })
            .collect();
        assert!(missing.is_empty(), "{tier:?}, {}: {missing:?}", set.id());
        let missing: Vec<_> = textures
            .iter()
            .filter(|texture| {
                assets::needed_files(folder.path(), std::slice::from_ref(texture), &[], packed)
                    .expect("the files of a texture")
                    .iter()
                    .any(|needed| !set.tier_files(tier).any(|file| file.path == needed))
            })
            .collect();
        assert!(missing.is_empty(), "{tier:?}, {}: {missing:#?}", set.id());
    }
}

#[test]
fn the_download_of_a_nook_has_each_file_of_its_scene() {
    assert_the_download_has_each_file(Tier::Nook);
}

#[test]
fn the_download_of_a_home_has_each_file_of_its_scene() {
    assert_the_download_has_each_file(Tier::Home);
}

#[test]
fn the_download_of_a_gallery_has_each_file_of_its_scene() {
    assert_the_download_has_each_file(Tier::Gallery);
}

#[test]
fn the_download_of_a_hall_has_each_file_of_its_scene() {
    assert_the_download_has_each_file(Tier::Hall);
}
