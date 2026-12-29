use super::*;
use crate::{
    BookInstance, Camera, ColorSpace, Frame, LightBake, Material, Mesh, Renderer, Scene, Settings,
};

#[test]
fn the_first_frame_with_leaves_that_are_cut_out_waits_for_no_new_pipeline() {
    let device = Device::without_gpu(|_| ());
    let camera = Camera::default();
    let [x, y, z] = camera.position;
    let leaves = |double_sided, x: f32| {
        let mesh = Mesh::cuboid([x, y, z - 2.5], [0.5, 1.0, 1.0], 0);
        let material = Material {
            alpha_cutoff: Some(0.5),
            double_sided,
            base_color_texture: Some(0),
            ..Material::default()
        };
        (mesh, material)
    };
    let (one_side, one_side_material) = leaves(false, x - 0.35);
    let (mut two_sides, two_sides_material) = leaves(true, x + 0.35);
    two_sides.material = 1;
    let scene = Scene {
        meshes: vec![one_side, two_sides],
        materials: vec![one_side_material, two_sides_material],
        textures: vec![crate::Texture::rgba(1, 1, vec![255; 4], ColorSpace::Srgb)],
        books: vec![BookInstance::default()],
        ..Scene::default()
    };
    let mut renderer = Renderer::new(&device, &scene, Settings::default()).unwrap();
    renderer.set_light_bake(LightBake {
        enabled: false,
        ..LightBake::default()
    });
    let colour_pipelines = || {
        let pipelines = device.0.scene_pipelines.lock();
        let mut kinds: Vec<String> = pipelines
            .keys()
            .filter(|k| matches!(k.kind, SceneKind::Mesh | SceneKind::MeshCutout))
            .map(|k| format!("{k:?}"))
            .collect();
        kinds.sort();
        kinds
    };
    let made = colour_pipelines();
    let target = new_pixel_buffer_on(&device.0, 64, 64).unwrap();
    let commands = CommandBufferRef::new(device.0.clone());
    let frame = Frame {
        camera,
        moved_books: &[],
    };
    renderer.encode_frame(&commands, &target, &frame).unwrap();
    commands.commit();
    assert_eq!(colour_pipelines(), made);
    let stats = renderer.last_stats();
    assert!(
        stats.draw_calls >= 2,
        "both meshes are in the picture: {stats:?}"
    );
}
