//! A test binary of its own: the choice of the assets and the record hold for the whole process.

use parking_lot::Mutex;
use ryn_library3d::Tier;
use ryn_library3d::materials::MaterialSet;
use ryn_scene3d::build::placements;
use ryn_scene3d::{Light, assets};

#[path = "support/material_libraries.rs"]
mod support;

static RECORD: Mutex<()> = Mutex::new(());

fn assert_the_download_has_each_model(tier: Tier) {
    let _record = RECORD.lock();
    let folder = tempfile::tempdir().expect("temp");
    assets::use_folder(Some(folder.path().to_path_buf()));
    assets::record();
    assets::clear_recorded();
    for library in support::libraries(tier) {
        placements(&library.layout, Light::Day);
    }
    let models = assets::recorded_models();
    assert!(!models.is_empty());
    for set in [MaterialSet::Mac, MaterialSet::Linux] {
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
    }
}

#[test]
fn the_download_of_a_nook_has_each_model_of_its_scene() {
    assert_the_download_has_each_model(Tier::Nook);
}

#[test]
fn the_download_of_a_home_has_each_model_of_its_scene() {
    assert_the_download_has_each_model(Tier::Home);
}

#[test]
fn the_download_of_a_gallery_has_each_model_of_its_scene() {
    assert_the_download_has_each_model(Tier::Gallery);
}

#[test]
fn the_download_of_a_hall_has_each_model_of_its_scene() {
    assert_the_download_has_each_model(Tier::Hall);
}
