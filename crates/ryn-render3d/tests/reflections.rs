//! The reflection probes of the rooms (docs/engine/render3d.md, "Reflection probes"). Offscreen
//! renders open no window, so these tests run on the host.
//!
//! Set `RYN_RENDER3D_OUT` to a folder to keep the images of the tests as PNG files.

use ryn_render3d::{
    Camera, Environment, Frame, Image, Lamp, LampKind, LightBake, LightStatus, Material, Mesh,
    PixelBufferRing, ReflectionProbe, Renderer, Scene, Settings,
};

const W: u32 = 320;
const H: u32 = 240;

/// A closed room of 6 × 3 × 8 m (x from -3 to 3, z from 0 to -8) with a dark glossy floor,
/// and a white panel on the far wall, on the right (x from 1 to 2.6), lit by a spot lamp.
/// (A reflection probe leaves out emissive meshes other than windows.)
fn room(probes: bool) -> Scene {
    let wall = 0;
    let floor = 1;
    let panel = 2;
    let mut meshes = vec![
        Mesh::cuboid([0.0, -0.1, -4.0], [6.4, 0.2, 8.4], floor),
        Mesh::cuboid([0.0, 3.1, -4.0], [6.4, 0.2, 8.4], wall),
        Mesh::cuboid([-3.1, 1.5, -4.0], [0.2, 3.0, 8.4], wall),
        Mesh::cuboid([3.1, 1.5, -4.0], [0.2, 3.0, 8.4], wall),
        Mesh::cuboid([0.0, 1.5, -8.1], [6.4, 3.0, 0.2], wall),
        Mesh::cuboid([0.0, 1.5, 0.1], [6.4, 3.0, 0.2], wall),
    ];
    meshes.push(Mesh::cuboid([1.8, 1.4, -7.98], [1.6, 2.0, 0.02], panel));
    let min = [-3.0, 0.0, -8.0];
    let max = [3.0, 3.0, 0.0];
    Scene {
        meshes,
        materials: vec![
            Material {
                base_color: [0.08; 3],
                roughness: 0.9,
                ..Material::default()
            },
            Material {
                base_color: [0.03; 3],
                roughness: 0.12,
                ..Material::default()
            },
            Material {
                base_color: [1.0; 3],
                roughness: 1.0,
                ..Material::default()
            },
        ],
        lamps: vec![Lamp {
            position: [1.8, 1.4, -6.5],
            color: [1.0; 3],
            intensity: 40.0,
            range: 4.0,
            kind: LampKind::Spot {
                direction: [0.0, 0.0, -1.0],
                inner_angle: 0.6,
                outer_angle: 0.8,
            },
        }],
        // The one probe of the scene stands in the near left corner: from there the
        // panel is far to the right.
        environment: Environment {
            probe: Some([-2.5, 1.5, -0.6]),
            ..Environment::default()
        },
        interior: vec![(min, max)],
        reflection_probes: if probes {
            vec![ReflectionProbe {
                capture: [0.0, 1.5, -4.0],
                bounds: (min, max),
                influence: (min, max),
            }]
        } else {
            Vec::new()
        },
        ..Scene::default()
    }
}

fn camera() -> Camera {
    Camera {
        position: [0.0, 1.6, -0.5],
        pitch: -0.25,
        ..Camera::default()
    }
}

fn render(scene: &Scene, name: &str) -> Image {
    let mut renderer = Renderer::with_default_device(
        scene,
        Settings {
            ambient_occlusion: false,
            exposure: 0.6,
            ..Settings::default()
        },
    )
    .unwrap();
    renderer.set_light_bake(LightBake {
        texels_per_metre: 8.0,
        samples: 64,
        shadow_samples: 16,
        ..LightBake::default()
    });
    let image = renderer
        .render_image(
            &Frame {
                camera: camera(),
                moved_books: &[],
            },
            W,
            H,
        )
        .unwrap();
    if let Ok(dir) = std::env::var("RYN_RENDER3D_OUT") {
        let _ = std::fs::create_dir_all(&dir);
        image
            .save_png(&std::path::Path::new(&dir).join(format!("reflections-{name}.png")))
            .unwrap();
    }
    image
}

fn lum(image: &Image, p: [f32; 3]) -> f32 {
    let [x, y] = camera().project(p, image.width, image.height).unwrap();
    let mut sum = 0.0;
    for dy in -2..=2 {
        for dx in -2..=2 {
            let c = image.pixel((x as i32 + dx) as u32, (y as i32 + dy) as u32);
            sum += 0.2126 * c[0] as f32 + 0.7152 * c[1] as f32 + 0.0722 * c[2] as f32;
        }
    }
    sum / 25.0
}

#[test]
fn a_glossy_floor_reflects_the_bright_panel_of_its_room_below_the_panel() {
    let local = render(&room(true), "local");
    let global = render(&room(false), "global");
    let under = [1.8, 0.0, -5.5];
    let left = [-1.8, 0.0, -5.5];
    let (lu, ll) = (lum(&local, under), lum(&local, left));
    let (gu, gl) = (lum(&global, under), lum(&global, left));
    eprintln!("local {lu} {ll}, global {gu} {gl}");
    assert!(lu > ll + 15.0, "local: under {lu}, left {ll}");
    assert!(
        lu - ll > 2.0 * (gu - gl).abs(),
        "local {lu} {ll}, global {gu} {gl}"
    );
}

#[test]
fn the_frames_of_a_window_that_draw_the_probes_feed_the_adaptive_quality() {
    // A window fades the baked light in: the environment and the probes draw over the frames
    // after the bake. The user sees these frames: they feed the adaptive quality too, so
    // that the detail is right when the fade is over.
    let mut renderer = Renderer::with_default_device(
        &room(true),
        Settings {
            ambient_occlusion: false,
            ..Settings::default()
        },
    )
    .unwrap();
    renderer.set_light_bake(LightBake {
        texels_per_metre: 4.0,
        samples: 32,
        shadow_samples: 8,
        ..LightBake::default()
    });
    renderer.set_adaptive_quality(Some(ryn_render3d::AdaptiveQuality::default()));
    let queue = renderer.device().new_command_queue();
    let mut ring = PixelBufferRing::new(W, H).unwrap();
    let mut frame = |renderer: &mut Renderer| {
        let cb = queue.new_command_buffer();
        renderer
            .encode_frame(
                cb,
                ring.next_buffer(),
                &Frame {
                    camera: camera(),
                    moved_books: &[],
                },
            )
            .unwrap();
        cb.commit();
        cb.wait_until_completed();
    };
    let start = std::time::Instant::now();
    while !matches!(renderer.light_status(), LightStatus::Ready { .. }) {
        assert!(
            start.elapsed().as_secs() < 60,
            "{:?}",
            renderer.light_status()
        );
        frame(&mut renderer);
    }
    // A budget that no frame keeps: the first frames after the bake, which draw the six
    // faces of the environment and then the probe, already lower the detail.
    renderer.set_adaptive_quality(Some(ryn_render3d::AdaptiveQuality {
        frame_budget_ms: 0.0001,
        ..Default::default()
    }));
    for _ in 0..4 {
        frame(&mut renderer);
    }
    let state = renderer.quality_state().unwrap();
    assert!(state.level > 0, "{state:?}");
    for _ in 0..120 {
        frame(&mut renderer);
    }
    let state = renderer.quality_state().unwrap();
    assert_eq!(
        state.render_scale,
        ryn_render3d::AdaptiveQuality::default().min_render_scale,
        "{state:?}"
    );
}
