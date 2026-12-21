//! The screen-space occlusion (docs/engine/render3d.md, "Screen-space occlusion"): the darker
//! contact at the foot of an object and in an inner corner, no change on open surfaces, and
//! a picture that does not crawl while the camera moves. Offscreen renders open no window,
//! so these tests run on the host.
//!
//! Set `RYN_RENDER3D_OUT` to a folder to keep the images of the tests as PNG files.

use ryn_render3d::{
    Camera, Environment, Frame, Image, LightBake, Material, Mesh, Renderer, Scene, Settings,
    tone_map::srgb_decode,
};

const W: u32 = 480;
const H: u32 = 300;

/// A floor and a wall behind it, with a 0.6 m box on the floor in front of the wall, lit
/// only by a flat ambient light: everything that the occlusion changes shows.
fn scene() -> Scene {
    Scene {
        materials: vec![Material {
            base_color: [0.7, 0.7, 0.7],
            roughness: 1.0,
            ..Material::default()
        }],
        meshes: vec![
            Mesh::cuboid([0.0, -0.05, -3.0], [8.0, 0.1, 8.0], 0),
            Mesh::cuboid([0.0, 1.5, -5.05], [8.0, 3.0, 0.1], 0),
            Mesh::cuboid([-0.8, 0.3, -3.0], [0.6, 0.6, 0.6], 0),
        ],
        environment: Environment {
            ambient: [0.6; 3],
            ..Environment::default()
        },
        background: [0.2; 3],
        ..Scene::default()
    }
}

fn camera() -> Camera {
    Camera {
        position: [0.0, 1.4, 0.5],
        pitch: -0.3,
        ..Camera::default()
    }
}

fn render(ao: bool, camera: Camera, name: &str) -> Image {
    let settings = Settings {
        ambient_occlusion: ao,
        ..Settings::default()
    };
    let mut renderer = Renderer::with_default_device(&scene(), settings).expect("renderer");
    renderer.set_light_bake(LightBake {
        enabled: false,
        ..LightBake::default()
    });
    let image = renderer
        .render_image(
            &Frame {
                camera,
                moved_books: &[],
            },
            W,
            H,
        )
        .expect("render");
    if let Ok(dir) = std::env::var("RYN_RENDER3D_OUT") {
        let _ = std::fs::create_dir_all(&dir);
        image
            .save_png(&std::path::Path::new(&dir).join(format!("occlusion-{name}.png")))
            .unwrap();
    }
    image
}

fn lum(image: &Image, camera: &Camera, p: [f32; 3]) -> f32 {
    let [x, y] = camera.project(p, W, H).expect("in front of the camera");
    let mut sum = 0.0;
    for dy in -1..=1 {
        for dx in -1..=1 {
            let px = image.pixel((x as i32 + dx) as u32, (y as i32 + dy) as u32);
            let c = [0, 1, 2].map(|i| srgb_decode(px[i] as f32 / 255.0));
            sum += 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
        }
    }
    sum / 9.0
}

#[test]
fn the_occlusion_darkens_the_foot_of_a_box_and_a_corner_and_not_an_open_floor() {
    let cam = camera();
    let off = render(false, cam, "off");
    let on = render(true, cam, "on");
    let ratio = |p: [f32; 3]| lum(&on, &cam, p) / lum(&off, &cam, p);
    let foot = ratio([-0.8, 0.0, -2.66]);
    assert!(foot < 0.85, "the foot of the box: {foot}");
    let corner = ratio([1.5, 0.0, -4.97]);
    assert!(
        corner < 0.9,
        "the corner of the floor and the wall: {corner}"
    );
    for p in [[1.2, 0.0, -2.0], [1.5, 1.6, -5.0]] {
        let open = ratio(p);
        assert!(open > 0.97, "open surface at {p:?}: {open}");
    }
}

#[test]
fn the_occlusion_does_not_crawl_while_the_camera_moves() {
    let a = render(true, camera(), "still-a");
    let b = render(true, camera(), "still-b");
    assert_eq!(a.rgba, b.rgba, "a still camera gives the same picture");
    // A camera that moves by a few millimetres: a point of the floor near the box keeps
    // its light, so the occlusion does not shimmer while the user walks.
    let p = [-0.8, 0.0, -2.62];
    let base = lum(&a, &camera(), p);
    for k in 1..=4 {
        let moved = Camera {
            position: [0.003 * k as f32, 1.4, 0.5 - 0.002 * k as f32],
            ..camera()
        };
        let image = render(true, moved, &format!("moved-{k}"));
        let l = lum(&image, &moved, p);
        assert!(
            (l - base).abs() < 0.04 * base,
            "move {k}: {l} against {base}"
        );
    }
}

/// A row of books with gaps on a shelf against a wall, and a book in the hand in front of
/// them: the occlusion pass leaves the book in the hand out, so its occlusion must not
/// darken it with the crevices of the shelf behind it.
#[test]
fn the_occlusion_of_the_shelf_does_not_darken_the_book_in_the_hand() {
    use ryn_render3d::{BookInstance, MovedBook, math::quat_from_yaw};
    let mut scene = scene();
    scene
        .meshes
        .push(Mesh::cuboid([0.0, 1.18, -0.5], [1.2, 0.04, 0.3], 0));
    scene
        .meshes
        .push(Mesh::cuboid([0.0, 1.45, -0.66], [1.2, 0.6, 0.02], 0));
    scene.books = (0..14)
        .map(|i| BookInstance {
            position: [-0.45 + 0.07 * i as f32, 1.31, -0.52],
            size: [0.03, 0.22, 0.2],
            color: [0.6, 0.6, 0.6],
            ..BookInstance::default()
        })
        .collect();
    let camera = Camera {
        position: [0.0, 1.35, 0.7],
        ..Camera::default()
    };
    let held = BookInstance {
        position: [0.0, 1.32, 0.2],
        rotation: quat_from_yaw(std::f32::consts::FRAC_PI_2),
        size: [0.03, 0.24, 0.16],
        color: [0.6, 0.6, 0.6],
        ..BookInstance::default()
    };
    let render = |ao: bool| {
        let mut renderer = Renderer::with_default_device(
            &scene,
            Settings {
                ambient_occlusion: ao,
                ..Settings::default()
            },
        )
        .expect("renderer");
        renderer.set_light_bake(LightBake {
            enabled: false,
            ..LightBake::default()
        });
        let image = renderer
            .render_image(
                &Frame {
                    camera,
                    moved_books: &[MovedBook::new(0, held)],
                },
                W,
                H,
            )
            .expect("render");
        if let Ok(dir) = std::env::var("RYN_RENDER3D_OUT") {
            let _ = std::fs::create_dir_all(&dir);
            image
                .save_png(&std::path::Path::new(&dir).join(format!("occlusion-held-{ao}.png")))
                .unwrap();
        }
        image
    };
    let (off, on) = (render(false), render(true));
    for dx in [-0.05f32, -0.025, 0.0, 0.025, 0.05] {
        for dy in [-0.08f32, 0.0, 0.08] {
            let p = [dx, 1.32 + dy, 0.2 + 0.016];
            let ratio = lum(&on, &camera, p) / lum(&off, &camera, p);
            assert!(ratio > 0.97, "the book in the hand at {p:?}: {ratio}");
        }
    }
}

#[test]
fn a_thin_post_casts_a_screen_space_shadow_of_the_sun() {
    // A post of 6 cm on the floor, the sun low from +x, and no shadow map: only the
    // screen-space shadow can darken the floor beside the post.
    let scene = Scene {
        materials: vec![Material {
            base_color: [0.6; 3],
            roughness: 1.0,
            ..Material::default()
        }],
        meshes: vec![
            Mesh::cuboid([0.0, -0.05, -3.0], [8.0, 0.1, 8.0], 0),
            Mesh::cuboid([0.0, 0.5, -2.5], [0.06, 1.0, 0.06], 0),
        ],
        sun: Some(ryn_render3d::Sun {
            direction: [1.0, 0.8, 0.0],
            color: [1.0; 3],
            intensity: 3.0,
            shadow: None,
        }),
        environment: Environment {
            ambient: [0.2; 3],
            ..Environment::default()
        },
        ..Scene::default()
    };
    let camera = Camera {
        position: [0.0, 1.2, -0.8],
        pitch: -0.55,
        ..Camera::default()
    };
    let render = |ao: bool| {
        let mut r = Renderer::with_default_device(
            &scene,
            Settings {
                ambient_occlusion: ao,
                ..Settings::default()
            },
        )
        .unwrap();
        r.set_light_bake(LightBake {
            enabled: false,
            ..LightBake::default()
        });
        r.render_image(
            &Frame {
                camera,
                moved_books: &[],
            },
            W,
            H,
        )
        .unwrap()
    };
    let (plain, shadowed) = (render(false), render(true));
    let shade = [-0.3, 0.0, -2.5];
    let open = [0.3, 0.0, -2.5];
    let (s0, s1) = (lum(&plain, &camera, shade), lum(&shadowed, &camera, shade));
    let (o0, o1) = (lum(&plain, &camera, open), lum(&shadowed, &camera, open));
    eprintln!("shade {s0} -> {s1}, open {o0} -> {o1}");
    assert!(s1 < 0.75 * s0, "shade {s0} -> {s1}");
    assert!(o1 > 0.9 * o0, "open {o0} -> {o1}");
}

fn render_scene(scene: &Scene, ao: bool, camera: Camera, name: &str) -> Image {
    let settings = Settings {
        ambient_occlusion: ao,
        ..Settings::default()
    };
    let mut renderer = Renderer::with_default_device(scene, settings).expect("renderer");
    renderer.set_light_bake(LightBake {
        enabled: false,
        ..LightBake::default()
    });
    let image = renderer
        .render_image(
            &Frame {
                camera,
                moved_books: &[],
            },
            W,
            H,
        )
        .expect("render");
    if let Ok(dir) = std::env::var("RYN_RENDER3D_OUT") {
        let _ = std::fs::create_dir_all(&dir);
        image
            .save_png(&std::path::Path::new(&dir).join(format!("occlusion-{name}.png")))
            .unwrap();
    }
    image
}

/// The occlusion of a far surface does not take the light of a near object in front of it:
/// a thin post 1 m in front of the dark corner of the floor and the wall leaves no bright rim
/// on the corner beside its silhouette (the upsampling of the occlusion follows the depth).
#[test]
fn a_near_object_leaves_no_bright_rim_on_the_occlusion_behind_it() {
    let post = |with: bool| {
        let mut s = scene();
        s.meshes.truncate(2);
        // A white post: its silhouette shows without the occlusion.
        s.materials.push(Material {
            base_color: [0.95; 3],
            roughness: 1.0,
            ..Material::default()
        });
        if with {
            s.meshes
                .push(Mesh::cuboid([0.3, 0.75, -4.0], [0.05, 1.5, 0.05], 1));
        }
        s
    };
    let cam = Camera {
        position: [0.0, 1.2, -0.5],
        pitch: -0.2,
        ..Camera::default()
    };
    let flat_without = render_scene(&post(false), false, cam, "rim-flat-without");
    let flat_with = render_scene(&post(true), false, cam, "rim-flat-with");
    let without = render_scene(&post(false), true, cam, "rim-without");
    let with = render_scene(&post(true), true, cam, "rim-with");
    let px = |i: &Image, x: u32, y: u32| {
        let p = i.pixel(x, y);
        p[0] as i32 + p[1] as i32 + p[2] as i32
    };
    let inside = |x: u32, y: u32| {
        (x.saturating_sub(2)..=(x + 2).min(W - 1)).any(|xx| {
            (y.saturating_sub(2)..=(y + 2).min(H - 1))
                .any(|yy| px(&flat_with, xx, yy) != px(&flat_without, xx, yy))
        })
    };
    let mut brighter = 0;
    let mut worst = 0;
    for y in 0..H {
        for x in 0..W {
            let d = px(&with, x, y) - px(&without, x, y);
            if d > 6 && !inside(x, y) {
                brighter += 1;
                worst = worst.max(d);
            }
        }
    }
    assert!(
        brighter < 8,
        "{brighter} pixels beside the post are brighter with it (at most {worst} / 765)"
    );
}
