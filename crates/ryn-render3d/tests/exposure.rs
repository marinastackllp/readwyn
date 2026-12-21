//! The room metering of the exposure (docs/engine/render3d.md, "Exposure"): the light level of each
//! room from the bake, and an exposure that follows the room of the view. Offscreen renders
//! open no window, so these tests run on the host.
//!
//! Set `RYN_RENDER3D_OUT` to a folder to keep the images of the tests as PNG files.

use ryn_render3d::{
    Camera, Frame, Image, Lamp, LampKind, LightBake, Material, Mesh, Renderer, Scene, Settings,
    tone_map::srgb_decode,
};

const W: u32 = 240;
const H: u32 = 160;

fn two_rooms() -> Scene {
    let t = 0.1;
    let white = 0;
    let mut shell = Vec::new();
    shell.push(Mesh::cuboid(
        [0.0, -t / 2.0, 0.0],
        [8.0 + 2.0 * t, t, 4.0 + 2.0 * t],
        white,
    ));
    shell.push(Mesh::cuboid(
        [0.0, 3.0 + t / 2.0, 0.0],
        [8.0 + 2.0 * t, t, 4.0 + 2.0 * t],
        white,
    ));
    for z in [-2.0 - t / 2.0, 2.0 + t / 2.0] {
        shell.push(Mesh::cuboid([0.0, 1.5, z], [8.0 + 2.0 * t, 3.0, t], white));
    }
    for x in [-4.0 - t / 2.0, 0.0, 4.0 + t / 2.0] {
        shell.push(Mesh::cuboid([x, 1.5, 0.0], [t, 3.0, 4.0], white));
    }
    let lamp = |x: f32, intensity: f32| Lamp {
        position: [x, 2.5, 0.0],
        color: [1.0; 3],
        intensity,
        range: 8.0,
        kind: LampKind::Point,
    };
    Scene {
        materials: vec![Material {
            base_color: [0.7; 3],
            roughness: 1.0,
            ..Material::default()
        }],
        meshes: shell,
        lamps: vec![lamp(-2.0, 6.0), lamp(2.0, 0.6)],
        interior: vec![
            ([-4.0, 0.0, -2.0], [-t / 2.0, 3.0, 2.0]),
            ([t / 2.0, 0.0, -2.0], [4.0, 3.0, 2.0]),
        ],
        ..Scene::default()
    }
}

fn middle(image: &Image) -> f32 {
    let mut sum = 0.0;
    for dy in -4..=4i32 {
        for dx in -4..=4i32 {
            let p = image.pixel((W as i32 / 2 + dx) as u32, (H as i32 / 2 + dy) as u32);
            let c = [0, 1, 2].map(|i| srgb_decode(p[i] as f32 / 255.0));
            sum += 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
        }
    }
    sum / 81.0
}

fn render(metering: f32, room_x: f32, name: &str) -> f32 {
    let scene = two_rooms();
    let mut renderer = Renderer::with_default_device(&scene, Settings::default()).unwrap();
    renderer.set_light_bake(LightBake {
        texels_per_metre: 8.0,
        samples: 64,
        shadow_samples: 8,
        ..LightBake::default()
    });
    renderer.wait_for_light();
    let level = renderer.light_level().expect("a light level");
    renderer.set_settings(Settings {
        // The dim room above the toe of the tone map, where the output follows the input.
        exposure: 0.5 / level,
        room_metering: metering,
        ambient_occlusion: false,
        ..Settings::default()
    });
    let yaw = if room_x < 0.0 {
        std::f32::consts::FRAC_PI_2
    } else {
        -std::f32::consts::FRAC_PI_2
    };
    let image = renderer
        .render_image(
            &Frame {
                camera: Camera {
                    position: [room_x, 1.5, 0.0],
                    yaw,
                    ..Camera::default()
                },
                moved_books: &[],
            },
            W,
            H,
        )
        .unwrap();
    if let Ok(dir) = std::env::var("RYN_RENDER3D_OUT") {
        let _ = std::fs::create_dir_all(&dir);
        image
            .save_png(&std::path::Path::new(&dir).join(format!("exposure-{name}.png")))
            .unwrap();
    }
    middle(&image)
}

#[test]
fn the_room_metering_brightens_a_dim_room_and_darkens_a_bright_room() {
    let dim_plain = render(0.0, 2.0, "dim-plain");
    let dim_metered = render(1.0, 2.0, "dim-metered");
    let bright_plain = render(0.0, -2.0, "bright-plain");
    let bright_metered = render(1.0, -2.0, "bright-metered");
    assert!(
        dim_plain < 0.5 * bright_plain,
        "plain: dim {dim_plain}, bright {bright_plain}"
    );
    assert!(
        dim_metered > 1.3 * dim_plain,
        "dim: {dim_metered} against {dim_plain}"
    );
    assert!(
        bright_metered < bright_plain / 1.3,
        "bright: {bright_metered} against {bright_plain}"
    );
    // At most a factor of 2 (the shoulder of the tone map only flattens the change).
    assert!(
        bright_metered > 0.45 * bright_plain,
        "at most a factor of 2"
    );
}

fn render_view_metered(view_metering: f32, room_x: f32, name: &str) -> (f32, f32) {
    render_view_metered_at(view_metering, room_x, 1.0, name)
}

fn render_view_metered_at(view_metering: f32, room_x: f32, boost: f32, name: &str) -> (f32, f32) {
    let scene = two_rooms();
    let mut renderer = Renderer::with_default_device(&scene, Settings::default()).unwrap();
    renderer.set_light_bake(LightBake {
        texels_per_metre: 8.0,
        samples: 64,
        shadow_samples: 8,
        ..LightBake::default()
    });
    renderer.wait_for_light();
    let level = renderer.light_level().expect("a light level");
    renderer.set_settings(Settings {
        exposure: 0.5 * boost / level,
        view_metering,
        view_key: 0.18,
        ambient_occlusion: false,
        ..Settings::default()
    });
    let yaw = if room_x < 0.0 {
        std::f32::consts::FRAC_PI_2
    } else {
        -std::f32::consts::FRAC_PI_2
    };
    let image = renderer
        .render_image_settled(
            &Frame {
                camera: Camera {
                    position: [room_x, 1.5, 0.0],
                    yaw,
                    ..Camera::default()
                },
                moved_books: &[],
            },
            W,
            H,
        )
        .unwrap();
    if let Ok(dir) = std::env::var("RYN_RENDER3D_OUT") {
        let _ = std::fs::create_dir_all(&dir);
        image
            .save_png(&std::path::Path::new(&dir).join(format!("exposure-{name}.png")))
            .unwrap();
    }
    (middle(&image), renderer.view_metering().1)
}

#[test]
fn the_view_metering_exposes_a_dim_view_brighter_and_a_bright_view_darker() {
    let (dim_plain, f) = render_view_metered(0.0, 2.0, "view-dim-plain");
    assert_eq!(f, 1.0);
    let (dim_metered, f_dim) = render_view_metered(1.0, 2.0, "view-dim-metered");
    let (bright_plain, _) = render_view_metered(0.0, -2.0, "view-bright-plain");
    let (bright_metered, f_bright) = render_view_metered(1.0, -2.0, "view-bright-metered");
    eprintln!(
        "dim {dim_plain} -> {dim_metered} (×{f_dim}), bright {bright_plain} -> {bright_metered} (×{f_bright})"
    );
    assert!(f_dim > 1.3 && dim_metered > 1.3 * dim_plain, "dim ×{f_dim}");
    assert!(
        f_bright < 1.0 / 1.3 && bright_metered < bright_plain / 1.2,
        "bright ×{f_bright}"
    );
    assert!(f_dim <= 2.5 + 1e-3 && f_bright >= 0.25 - 1e-3);
}

/// A view far brighter than its key (a table in the pool of its lamp at dusk, filling the
/// view of the seat) is exposed down by more than 2.5, at most by 4: at 1/2.5 the table was
/// near white, and a purple cover on it lavender.
#[test]
fn a_view_far_brighter_than_its_key_is_exposed_down_by_up_to_four() {
    let (_, f) = render_view_metered_at(1.0, -2.0, 8.0, "view-very-bright");
    eprintln!("×{f}");
    assert!((0.25 - 1e-3..0.39).contains(&f), "×{f}");
}

#[test]
fn the_frames_of_a_window_meter_the_view_every_fourth_frame() {
    // A pass of compute at the end of every frame gives the work of other processes on a
    // busy GPU a place to come in; the exposure follows the view over 0.6 s, and a quarter of
    // the frames is enough.
    let scene = two_rooms();
    let mut renderer = Renderer::with_default_device(
        &scene,
        Settings {
            view_metering: 1.0,
            ambient_occlusion: false,
            ..Settings::default()
        },
    )
    .unwrap();
    renderer.set_light_bake(LightBake {
        enabled: false,
        ..LightBake::default()
    });
    let queue = renderer.device().new_command_queue();
    let mut ring = ryn_render3d::PixelBufferRing::new(W, H).unwrap();
    let mut metered = 0;
    for _ in 0..16 {
        let cb = queue.new_command_buffer();
        let stats = renderer
            .encode_frame(
                cb,
                ring.next_buffer(),
                &Frame {
                    camera: Camera {
                        position: [2.0, 1.5, 0.0],
                        ..Camera::default()
                    },
                    moved_books: &[],
                },
            )
            .unwrap();
        cb.commit();
        cb.wait_until_completed();
        metered += stats.metered as u32;
    }
    assert_eq!(metered, 4);
    // An offscreen render meters its frame.
    renderer
        .render_image(
            &Frame {
                camera: Camera::default(),
                moved_books: &[],
            },
            W,
            H,
        )
        .unwrap();
    assert!(renderer.last_stats().metered);
}
