use super::*;
use crate::{Renderer, Scene, Settings};

#[test]
fn a_new_renderer_has_the_pipelines_of_the_cut_out_leaves() {
    let _renderer = Renderer::with_default_device(&Scene::default(), Settings::default()).unwrap();
    let gpu = shared().unwrap();
    let pipelines = gpu.scene_pipelines.lock();
    for cull in [false, true] {
        let key = SceneKey {
            kind: SceneKind::MeshCutout,
            samples: if gpu.msaa4 { 4 } else { 1 },
            clockwise: false,
            cull,
        };
        assert!(pipelines.contains_key(&key), "{key:?}");
    }
}
