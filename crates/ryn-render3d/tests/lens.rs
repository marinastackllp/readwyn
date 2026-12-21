//! The lens of the picture (docs/engine/render3d.md, "Lens"): the bloom, the chromatic aberration,
//! and the barrel distortion. Offscreen renders open no window, so these tests run on the
//! host.
//!
//! Set `RYN_RENDER3D_OUT` to a folder to keep the images of the tests as PNG files.

use ryn_render3d::{Camera, Frame, Grade, Image, Material, Mesh, Renderer, Scene, Settings};

const W: u32 = 320;
const H: u32 = 200;

fn render(scene: &Scene, settings: Settings, name: &str) -> Image {
    let mut renderer = Renderer::with_default_device(scene, settings).expect("renderer");
    let image = renderer
        .render_image(
            &Frame {
                camera: Camera {
                    position: [0.0, 1.0, 0.0],
                    ..Camera::default()
                },
                moved_books: &[],
            },
            W,
            H,
        )
        .expect("render");
    if let Ok(dir) = std::env::var("RYN_RENDER3D_OUT") {
        let _ = std::fs::create_dir_all(&dir);
        image
            .save_png(&std::path::Path::new(&dir).join(format!("lens-{name}.png")))
            .unwrap();
    }
    image
}

fn panel_scene(x: f32, y: f32, w: f32, h: f32, brightness: f32) -> Scene {
    Scene {
        meshes: vec![
            Mesh::quad([-6.0, -3.0, -3.0], [12.0, 0.0, 0.0], [0.0, 8.0, 0.0], 0),
            Mesh::quad(
                [x - w / 2.0, y - h / 2.0, -2.99],
                [w, 0.0, 0.0],
                [0.0, h, 0.0],
                1,
            ),
        ],
        materials: vec![
            Material {
                base_color: [0.02; 3],
                ..Material::default()
            },
            Material {
                base_color: [0.0; 3],
                emissive: [brightness; 3],
                ..Material::default()
            },
        ],
        background: [0.0; 3],
        ..Scene::default()
    }
}

fn settings(grade: Grade) -> Settings {
    Settings {
        ambient_occlusion: false,
        grade,
        ..Settings::default()
    }
}

fn lum(p: [u8; 4]) -> f32 {
    0.2126 * p[0] as f32 + 0.7152 * p[1] as f32 + 0.0722 * p[2] as f32
}

#[test]
fn bloom_spreads_a_bright_panel_into_the_dark_around_it() {
    let scene = panel_scene(0.0, 1.0, 0.4, 0.4, 8.0);
    let plain = render(&scene, settings(Grade::default()), "plain");
    let glow = render(
        &scene,
        settings(Grade {
            bloom: 0.2,
            ..Grade::default()
        }),
        "bloom",
    );
    // The panel spans about 24 pixels around the middle; 10 pixels beside it the wall is
    // dark without the bloom and lit by the glow with it.
    let (x, y) = (W / 2 + 22, H / 2);
    assert!(lum(plain.pixel(x, y)) < 10.0, "{:?}", plain.pixel(x, y));
    assert!(
        lum(glow.pixel(x, y)) > lum(plain.pixel(x, y)) + 8.0,
        "{:?} {:?}",
        glow.pixel(x, y),
        plain.pixel(x, y)
    );
    assert!(lum(glow.pixel(8, 8)) < 12.0, "{:?}", glow.pixel(8, 8));
    assert!(lum(glow.pixel(W / 2, H / 2)) > 240.0);
}

fn edge_column(image: &Image, y: u32, channel: usize) -> f32 {
    let row: Vec<f32> = (0..image.width)
        .map(|x| image.pixel(x, y)[channel] as f32)
        .collect();
    let peak = row.iter().cloned().fold(0.0, f32::max);
    let half = peak / 2.0;
    for x in 1..row.len() {
        if row[x] >= half && row[x - 1] < half {
            return x as f32 - 1.0 + (half - row[x - 1]) / (row[x] - row[x - 1]);
        }
    }
    panic!("no edge in row {y}");
}

#[test]
fn barrel_distortion_bends_a_straight_edge_near_the_side_of_the_frame() {
    let scene = panel_scene(1.9, 1.0, 1.0, 6.0, 1.0);
    let straight = render(&scene, settings(Grade::default()), "straight");
    let bent = render(
        &scene,
        settings(Grade {
            distortion: 0.12,
            ..Grade::default()
        }),
        "barrel",
    );
    let bow = |image: &Image| edge_column(image, H / 2, 1) - edge_column(image, 6, 1);
    assert!(bow(&straight).abs() < 0.6, "{}", bow(&straight));
    // Barrel: the middle of the edge bows outward (to the right), away from the centre.
    assert!(bow(&bent) > 1.5, "{}", bow(&bent));
}

#[test]
fn chromatic_aberration_shifts_red_outward_and_blue_inward_at_the_sides() {
    let scene = panel_scene(1.9, 1.0, 1.0, 6.0, 1.0);
    let image = render(
        &scene,
        settings(Grade {
            chromatic_aberration: 0.01,
            ..Grade::default()
        }),
        "chromatic",
    );
    let (r, g, b) = (
        edge_column(&image, H / 2, 0),
        edge_column(&image, H / 2, 1),
        edge_column(&image, H / 2, 2),
    );
    // Red is larger: its edge lies farther from the centre (to the right) than green, and
    // blue nearer.
    assert!(r > g + 0.4 && g > b + 0.4, "r {r} g {g} b {b}");
    let middle = panel_scene(0.0, 1.0, 1.0, 6.0, 1.0);
    let image = render(
        &middle,
        settings(Grade {
            chromatic_aberration: 0.01,
            ..Grade::default()
        }),
        "chromatic-middle",
    );
    let (r, b) = (edge_column(&image, H / 2, 0), edge_column(&image, H / 2, 2));
    assert!((r - b).abs() < 0.5, "r {r} b {b}");
}

#[test]
fn the_lens_works_at_a_render_scale_below_one() {
    let scene = panel_scene(1.9, 1.0, 1.0, 6.0, 1.0);
    let bent = render(
        &scene,
        Settings {
            render_scale: 0.5,
            ..settings(Grade {
                distortion: 0.12,
                bloom: 0.1,
                ..Grade::default()
            })
        },
        "barrel-half",
    );
    let bow = edge_column(&bent, H / 2, 1) - edge_column(&bent, 6, 1);
    assert!(bow > 1.5, "{bow}");
}
