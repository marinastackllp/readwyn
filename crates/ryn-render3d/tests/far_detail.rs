//! The far detail of the dense models (docs/engine/render3d.md, "The far detail of the models"): a
//! dense mesh lit by the probes draws a part of its triangles where its cells cover less
//! than a pixel, and it looks the same. Offscreen renders open no window, so these tests run
//! on the host.
//!
//! Set `RYN_RENDER3D_OUT` to a folder to keep the images of the tests as PNG files.

use ryn_render3d::{
    Camera, Frame, FrameStats, Image, LightBake, Material, Mesh, MeshLighting, Renderer, Scene,
    Settings, ShadowQuality,
};

/// A sphere of 256 × 512 quads (262,144 triangles), 1 m across, at `center`: a dense
/// model, white and emissive, so that the light does not change its pixels.
fn scene(center: [f32; 3]) -> Scene {
    let (rings, segments, r) = (256u32, 512u32, 0.5f32);
    let mut mesh = Mesh {
        material: 0,
        lighting: MeshLighting::Probes,
        ..Mesh::default()
    };
    for i in 0..=rings {
        let theta = std::f32::consts::PI * i as f32 / rings as f32;
        for j in 0..=segments {
            let phi = std::f32::consts::TAU * j as f32 / segments as f32;
            let d = [
                theta.sin() * phi.cos(),
                theta.cos(),
                theta.sin() * phi.sin(),
            ];
            mesh.normals.push(d);
            mesh.positions.push([
                center[0] + r * d[0],
                center[1] + r * d[1],
                center[2] + r * d[2],
            ]);
        }
    }
    for i in 0..rings {
        for j in 0..segments {
            let a = i * (segments + 1) + j;
            let b = a + segments + 1;
            mesh.indices
                .extend_from_slice(&[a, a + 1, b, b, a + 1, b + 1]);
        }
    }
    Scene {
        materials: vec![Material {
            base_color: [0.0; 3],
            emissive: [1.0; 3],
            ..Material::default()
        }],
        meshes: vec![mesh],
        background: [0.0; 3],
        ..Scene::default()
    }
}

const TRIANGLES: u32 = 2 * 256 * 512;

fn settings() -> Settings {
    Settings {
        shadows: ShadowQuality::Off,
        ambient_occlusion: false,
        exposure: 0.5,
        ..Settings::default()
    }
}

fn camera(distance: f32) -> (Scene, Camera) {
    (
        scene([0.0, 1.5, -distance]),
        Camera {
            position: [0.0, 1.5, 0.0],
            fov_y: 10f32.to_radians(),
            ..Camera::default()
        },
    )
}

fn render(scene: &Scene, camera: Camera, bake: bool, name: &str) -> (Image, FrameStats) {
    let mut renderer = Renderer::with_default_device(scene, settings()).expect("renderer");
    renderer.set_light_bake(LightBake {
        enabled: bake,
        ..LightBake::default()
    });
    let image = renderer
        .render_image(
            &Frame {
                camera,
                moved_books: &[],
            },
            320,
            200,
        )
        .expect("render");
    if let Ok(dir) = std::env::var("RYN_RENDER3D_OUT") {
        let _ = std::fs::create_dir_all(&dir);
        image
            .save_png(&std::path::Path::new(&dir).join(format!("{name}.png")))
            .unwrap();
    }
    (image, renderer.last_stats())
}

#[test]
fn a_near_dense_model_draws_all_its_triangles() {
    let (scene, camera) = camera(2.0);
    let (_, stats) = render(&scene, camera, true, "far-detail-near");
    assert_eq!(stats.mesh_triangles, TRIANGLES);
}

#[test]
fn a_far_dense_model_draws_a_part_of_its_triangles_and_looks_the_same() {
    // 30 m away, a cell of 2 cm covers less than a pixel of this lens.
    let (scene, camera) = camera(30.0);
    let (far, stats) = render(&scene, camera, true, "far-detail-far");
    assert!(
        stats.mesh_triangles * 3 < TRIANGLES,
        "{} of {TRIANGLES} triangles",
        stats.mesh_triangles
    );
    // Without the bake, the renderer has no far detail: the whole sphere.
    let (full, stats) = render(&scene, camera, false, "far-detail-full");
    assert_eq!(stats.mesh_triangles, TRIANGLES);
    let lit = |i: &Image| {
        (0..i.height)
            .flat_map(|y| (0..i.width).map(move |x| (x, y)))
            .filter(|&(x, y)| i.pixel(x, y)[1] > 60)
            .count()
    };
    let (a, b) = (lit(&far), lit(&full));
    assert!(b > 500, "the sphere covers {b} pixels");
    assert!(
        (a as f32 - b as f32).abs() < 0.04 * b as f32,
        "the far detail covers {a} pixels, the model {b}"
    );
    let mut differ = 0;
    for y in 0..far.height {
        for x in 0..far.width {
            let (p, q) = (far.pixel(x, y), full.pixel(x, y));
            if (p[1] as i32 - q[1] as i32).abs() > 24 {
                differ += 1;
            }
        }
    }
    assert!(differ * 25 < b, "{differ} pixels differ");
}
