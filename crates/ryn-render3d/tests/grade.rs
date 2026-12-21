//! The grade of the picture after the tone map (docs/engine/render3d.md, "Tone map"). Offscreen
//! renders open no window, so these tests run on the host.

use ryn_render3d::{Camera, Frame, Grade, Material, Mesh, Renderer, Scene, Settings};

/// True on the paravirtual Metal driver of a VM. Its upscale of a lower render scale is not
/// the upscale of a real GPU: the tests of the upscale hold on a real GPU and on lavapipe.
fn paravirtual_driver() -> bool {
    Renderer::with_default_device(&Scene::default(), Settings::default())
        .is_ok_and(|renderer| renderer.capabilities().device_name.contains("Paravirtual"))
}

fn wall(color: [f32; 3], grade: Grade) -> [u8; 3] {
    let scene = Scene {
        meshes: vec![Mesh::quad(
            [-6.0, -3.0, -3.0],
            [12.0, 0.0, 0.0],
            [0.0, 8.0, 0.0],
            0,
        )],
        materials: vec![Material {
            base_color: [0.0; 3],
            emissive: color,
            ..Material::default()
        }],
        ..Scene::default()
    };
    let settings = Settings {
        ambient_occlusion: false,
        grade,
        ..Settings::default()
    };
    let mut renderer = Renderer::with_default_device(&scene, settings).expect("renderer");
    let image = renderer
        .render_image(
            &Frame {
                camera: Camera {
                    position: [0.0, 1.0, 0.0],
                    ..Camera::default()
                },
                moved_books: &[],
            },
            64,
            40,
        )
        .expect("render");
    let p = image.pixel(32, 20);
    [p[0], p[1], p[2]]
}

fn edge_row(settings: Settings) -> Vec<i32> {
    let scene = Scene {
        meshes: vec![
            Mesh::quad([-6.0, -3.0, -3.0], [12.0, 0.0, 0.0], [0.0, 8.0, 0.0], 0),
            Mesh::quad([0.03, -3.0, -2.99], [6.0, 0.0, 0.0], [0.0, 8.0, 0.0], 1),
        ],
        materials: vec![
            Material {
                base_color: [0.0; 3],
                emissive: [0.05; 3],
                ..Material::default()
            },
            Material {
                base_color: [0.0; 3],
                emissive: [0.6; 3],
                ..Material::default()
            },
        ],
        ..Scene::default()
    };
    let mut renderer = Renderer::with_default_device(&scene, settings).expect("renderer");
    let (w, h) = (160, 100);
    let image = renderer
        .render_image(
            &Frame {
                camera: Camera {
                    position: [0.0, 1.0, 0.0],
                    ..Camera::default()
                },
                moved_books: &[],
            },
            w,
            h,
        )
        .expect("render");
    (0..w).map(|x| image.pixel(x, h / 2)[1] as i32).collect()
}

#[test]
fn the_softness_of_the_lens_spreads_an_edge_over_two_pixels() {
    let plain = Settings {
        ambient_occlusion: false,
        ..Settings::default()
    };
    let soft = Settings {
        grade: Grade {
            softness: 1.0,
            ..Grade::default()
        },
        ..plain
    };
    let between = |row: &[i32]| {
        let (dark, bright) = (row[10], row[row.len() - 10]);
        row.iter()
            .filter(|&&v| v > dark + 10 && v < bright - 10)
            .count()
    };
    let (a, b) = (edge_row(plain), edge_row(soft));
    assert!(between(&b) > between(&a), "{a:?}\n{b:?}");
    assert!(between(&b) <= 4, "{b:?}");
}

#[test]
fn the_upscale_of_a_lower_render_scale_draws_no_halo_at_an_edge() {
    if paravirtual_driver() {
        ryn_test_rules::skip("the GPU is the paravirtual GPU of a VM: the test does not run");
        return;
    }
    // A bright panel on a dark wall at half the render scale. A sharpening filter (a
    // Catmull-Rom cubic) draws the dark side darker and the bright side brighter along the
    // edge: the halo of a sharpened picture.
    let scene = Scene {
        meshes: vec![
            Mesh::quad([-6.0, -3.0, -3.0], [12.0, 0.0, 0.0], [0.0, 8.0, 0.0], 0),
            Mesh::quad([0.03, -3.0, -2.99], [6.0, 0.0, 0.0], [0.0, 8.0, 0.0], 1),
        ],
        materials: vec![
            Material {
                base_color: [0.0; 3],
                emissive: [0.05; 3],
                ..Material::default()
            },
            Material {
                base_color: [0.0; 3],
                emissive: [0.6; 3],
                ..Material::default()
            },
        ],
        ..Scene::default()
    };
    let settings = Settings {
        ambient_occlusion: false,
        render_scale: 0.5,
        ..Settings::default()
    };
    let mut renderer = Renderer::with_default_device(&scene, settings).expect("renderer");
    let (w, h) = (160, 100);
    let image = renderer
        .render_image(
            &Frame {
                camera: Camera {
                    position: [0.0, 1.0, 0.0],
                    ..Camera::default()
                },
                moved_books: &[],
            },
            w,
            h,
        )
        .expect("render");
    let row: Vec<i32> = (0..w).map(|x| image.pixel(x, h / 2)[1] as i32).collect();
    let dark = row[10];
    let bright = row[w as usize - 10];
    assert!(bright > dark + 100, "{dark} {bright}");
    let (lo, hi) = (*row.iter().min().unwrap(), *row.iter().max().unwrap());
    assert!(lo >= dark - 2 && hi <= bright + 2, "{row:?}");
}

#[test]
fn below_half_the_render_scale_the_upscale_is_one_bilinear_sample() {
    if paravirtual_driver() {
        ryn_test_rules::skip("the GPU is the paravirtual GPU of a VM: the test does not run");
        return;
    }
    // The lowest levels of the adaptive quality (docs/engine/render3d.md, "Adaptive quality"):
    // below the render scale 0.5, the upscale takes one bilinear sample, which spreads an
    // edge over two texels of the render area. The cubic of five samples spreads it over
    // four, at about 0.5 ms more of a 5K frame.
    let scene = Scene {
        meshes: vec![
            Mesh::quad([-6.0, -3.0, -3.0], [12.0, 0.0, 0.0], [0.0, 8.0, 0.0], 0),
            Mesh::quad([0.03, -3.0, -2.99], [6.0, 0.0, 0.0], [0.0, 8.0, 0.0], 1),
        ],
        materials: vec![
            Material {
                base_color: [0.0; 3],
                emissive: [0.05; 3],
                ..Material::default()
            },
            Material {
                base_color: [0.0; 3],
                emissive: [0.6; 3],
                ..Material::default()
            },
        ],
        ..Scene::default()
    };
    let render = |render_scale: f32, w: u32, h: u32| {
        let settings = Settings {
            ambient_occlusion: false,
            render_scale,
            ..Settings::default()
        };
        let mut renderer = Renderer::with_default_device(&scene, settings).expect("renderer");
        renderer
            .render_image(
                &Frame {
                    camera: Camera {
                        position: [0.0, 1.0, 0.0],
                        ..Camera::default()
                    },
                    moved_books: &[],
                },
                w,
                h,
            )
            .expect("render")
    };
    // The render area of 200 × 100 at the render scale S is the picture of the same view at
    // 200 S × 100 S. The middle row of its bilinear upscale.
    let (w, h) = (200u32, 100u32);
    let largest_difference_from_bilinear = |render_scale: f32| {
        let (sw, sh) = (
            (w as f32 * render_scale).round() as u32,
            (h as f32 * render_scale).round() as u32,
        );
        let small = render(1.0, sw, sh);
        let up = render(render_scale, w, h);
        let sy = (((h / 2) as f32 + 0.5) / h as f32 * sh as f32 - 0.5).round() as u32;
        let mut worst = 0;
        for x in 0..w {
            let u = (x as f32 + 0.5) / w as f32 * sw as f32 - 0.5;
            let x0 = u.floor().clamp(0.0, (sw - 1) as f32) as u32;
            let x1 = (x0 + 1).min(sw - 1);
            let t = (u - x0 as f32).clamp(0.0, 1.0);
            let a = small.pixel(x0, sy)[1] as f32;
            let b = small.pixel(x1, sy)[1] as f32;
            let expected = (a + (b - a) * t).round() as i32;
            let got = up.pixel(x, h / 2)[1] as i32;
            worst = worst.max((got - expected).abs());
        }
        eprintln!("render scale {render_scale}: at most {worst} from the bilinear upscale");
        worst
    };
    // The picture interpolates its stored (sRGB) values. The cubic was up to 3 off.
    assert!(largest_difference_from_bilinear(0.4) <= 1);
}

#[test]
fn the_shadow_saturation_turns_dark_warm_tones_toward_grey_and_keeps_bright_ones() {
    // The plaster at the foot of a stair at dusk, and a bright warm wall.
    let dark = [0.17 * 0.25, 0.09 * 0.25, 0.007 * 0.25];
    let bright = [0.9, 0.6, 0.3];
    let plain = Grade::default();
    let photo = Grade {
        shadow_saturation: 0.5,
        ..Grade::default()
    };
    let ratio = |c: [u8; 3]| c[2] as f32 / c[0] as f32;
    let (a, b) = (wall(dark, plain), wall(dark, photo));
    assert!(ratio(b) > ratio(a) + 0.15, "plain {a:?}, graded {b:?}");
    let (a, b) = (wall(bright, plain), wall(bright, photo));
    for i in 0..3 {
        assert!(
            (a[i] as i32 - b[i] as i32).abs() <= 2,
            "plain {a:?}, graded {b:?}"
        );
    }
}
