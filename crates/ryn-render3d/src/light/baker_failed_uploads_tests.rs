use std::path::{Path, PathBuf};

use super::*;
use crate::{BookInstance, LightBake, Material, Scene};

fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("ryn-light-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn cube(dir: &Path, probe_spacing: f32) -> BakeInput {
    let scene = Scene {
        meshes: vec![Mesh::cuboid([0.0; 3], [1.0; 3], 0)],
        materials: vec![Material::default()],
        books: vec![BookInstance::default()],
        ..Scene::default()
    };
    let config = LightBake {
        cache_dir: Some(dir.into()),
        probe_spacing,
        samples: 1,
        shadow_samples: 1,
        bounces: 1,
        ..LightBake::default()
    };
    BakeInput::from_scene(&scene, config)
}

fn light(device: &Device, input: &BakeInput) -> Result<BakeResult, Error> {
    run(device, input, &AtomicU32::new(0))
}

#[test]
fn a_light_from_the_cache_that_the_gpu_cannot_hold_fails() {
    let dir = folder("failed-uploads");
    let large = Device::without_gpu(|_| {});
    let few = cube(&dir, 1.0);
    let many = cube(&dir, 0.25);
    for input in [&few, &many] {
        assert!(!light(&large, input).unwrap().from_cache);
        assert!(light(&large, input).unwrap().from_cache);
    }
    let no_atlas = Device::without_gpu(|l| l.max_texture_dimension_2d = 4);
    let no_vertices = Device::without_gpu(|l| l.max_buffer_size = 1400);
    let no_probes = Device::without_gpu(|l| l.max_buffer_size = 4_000);
    let failed = [
        light(&no_atlas, &few).is_err(),
        light(&no_vertices, &few).is_err(),
        light(&no_probes, &many).is_err(),
    ];
    let _ = std::fs::remove_dir_all(dir);
    assert_eq!(failed, [true; 3], "the atlas, the vertices, the probes");
}

#[test]
fn a_failed_upload_does_not_fail_the_next_bake() {
    let dir = folder("next-bake");
    let many = cube(&dir, 0.1);
    light(&Device::without_gpu(|_| {}), &many).unwrap();
    let small = Device::without_gpu(|l| l.max_buffer_size = 60_000);
    assert!(light(&small, &many).is_err());
    let next = light(&small, &cube(&dir, 1.0)).map(|l| l.from_cache);
    let _ = std::fs::remove_dir_all(dir);
    assert!(matches!(next, Ok(false)), "{next:?}");
}
