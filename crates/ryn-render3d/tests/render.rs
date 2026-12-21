//! Offscreen renders of small scenes, checked at known pixels
//! (docs/build-and-test.md, "Run the tests").
//! Offscreen Metal rendering opens no window, so these tests run on the host.
//!
//! Set `RYN_RENDER3D_OUT` to a folder to keep the images of the tests as PNG files.

use std::f32::consts::{FRAC_PI_2, PI};

use ryn_render3d::{
    BookInstance, Camera, Environment, Frame, Image, Lamp, LampKind, LightBake, Material, Mesh,
    MovedBook, PixelBufferRing, Renderer, Scene, Settings, ShadowQuality, Sun, SunShadow, Texture,
    ToneMap, math::quat_from_yaw, tone_map::display_value,
};

const W: u32 = 320;
const H: u32 = 200;

fn render(scene: &Scene, settings: Settings, camera: Camera, name: &str) -> Image {
    render_moved(scene, settings, camera, &[], name)
}

/// A render without the baked light: the direct light, the shadow map, and the probe
/// only (docs/engine/render3d.md, "Baked light").
fn render_unbaked(scene: &Scene, settings: Settings, camera: Camera, name: &str) -> Image {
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
    save(&image, name);
    image
}

fn render_moved(
    scene: &Scene,
    settings: Settings,
    camera: Camera,
    moved: &[MovedBook],
    name: &str,
) -> Image {
    let mut renderer = Renderer::with_default_device(scene, settings).expect("renderer");
    let image = renderer
        .render_image(
            &Frame {
                camera,
                moved_books: moved,
            },
            W,
            H,
        )
        .expect("render");
    save(&image, name);
    image
}

fn save(image: &Image, name: &str) {
    if let Ok(dir) = std::env::var("RYN_RENDER3D_OUT") {
        let _ = std::fs::create_dir_all(&dir);
        image
            .save_png(&std::path::Path::new(&dir).join(format!("{name}.png")))
            .unwrap();
    }
}

fn at(image: &Image, camera: &Camera, p: [f32; 3]) -> [u8; 3] {
    let [x, y] = camera
        .project(p, image.width, image.height)
        .expect("in front of the camera");
    let px = image.pixel(x as u32, y as u32);
    [px[0], px[1], px[2]]
}

fn luminance(c: [u8; 3]) -> f32 {
    0.2126 * c[0] as f32 + 0.7152 * c[1] as f32 + 0.0722 * c[2] as f32
}

fn near(a: [u8; 3], b: [u8; 3], tolerance: i32) -> bool {
    a.iter()
        .zip(b)
        .all(|(x, y)| (*x as i32 - y as i32).abs() <= tolerance)
}

fn front_camera() -> Camera {
    Camera {
        position: [0.0, 1.5, 0.0],
        ..Camera::default()
    }
}

fn sun_from(direction: [f32; 3], shadow: Option<SunShadow>) -> Option<Sun> {
    Some(Sun {
        direction,
        color: [1.0; 3],
        intensity: 3.0,
        shadow,
    })
}

#[test]
fn the_tone_map_maps_known_hdr_values_to_known_srgb_values() {
    let camera = front_camera();
    for (curve, exposure, hdr) in [
        (ToneMap::Neutral, 1.0, [0.0, 0.0, 0.0]),
        (ToneMap::Neutral, 1.0, [0.18, 0.18, 0.18]),
        (ToneMap::Neutral, 1.0, [0.5, 0.5, 0.5]),
        (ToneMap::Neutral, 1.0, [1.0, 1.0, 1.0]),
        (ToneMap::Neutral, 1.0, [4.0, 4.0, 4.0]),
        (ToneMap::Neutral, 1.0, [2.0, 0.5, 0.1]),
        (ToneMap::Neutral, 2.0, [0.25, 0.1, 0.05]),
        (ToneMap::AcesFilmic, 1.0, [0.18, 0.5, 2.0]),
    ] {
        let scene = Scene {
            background: hdr,
            ..Scene::default()
        };
        let settings = Settings {
            tone_map: curve,
            exposure,
            ..Settings::default()
        };
        let image = render(&scene, settings, camera, "tone-map");
        let expected = display_value(curve, exposure, hdr);
        for (x, y) in [(0, 0), (W / 2, H / 2), (W - 1, H - 1)] {
            let p = image.pixel(x, y);
            assert!(
                near([p[0], p[1], p[2]], expected, 1),
                "{curve:?} × {exposure} of {hdr:?}: {p:?}, expected {expected:?}"
            );
            assert_eq!(p[3], 255);
        }
    }
}

fn wall_and_box() -> Scene {
    Scene {
        materials: vec![
            Material {
                base_color: [0.5, 0.5, 0.5],
                roughness: 1.0,
                ..Material::default()
            },
            Material {
                base_color: [0.8, 0.05, 0.05],
                roughness: 0.7,
                ..Material::default()
            },
        ],
        meshes: vec![
            Mesh::quad([-5.0, -1.0, -6.0], [10.0, 0.0, 0.0], [0.0, 5.0, 0.0], 0),
            Mesh::cuboid([0.0, 1.5, -3.0], [1.0, 1.0, 1.0], 1),
        ],
        sun: sun_from([0.0, 0.0, 1.0], None),
        background: [0.1, 0.2, 0.4],
        ..Scene::default()
    }
}

#[test]
fn a_lit_box_in_front_of_a_wall_shows_its_colour_and_the_wall_around_it() {
    let camera = front_camera();
    let image = render_unbaked(&wall_and_box(), Settings::default(), camera, "wall-and-box");

    let red = at(&image, &camera, [0.0, 1.5, -2.5]);
    assert!(
        red[0] > 150 && red[1] < red[0] / 2 && red[2] < red[0] / 2,
        "box: {red:?}"
    );

    // The wall faces the sun: a white Lambert surface reflects E / π.
    let wall = at(&image, &camera, [-3.0, 1.5, -6.0]);
    let expected = display_value(ToneMap::Neutral, 1.0, [0.5 * 3.0 / PI; 3]);
    assert!(
        near(wall, expected, 8),
        "wall: {wall:?}, expected about {expected:?}"
    );

    let sky = image.pixel(W / 2, 2);
    assert!(near(
        [sky[0], sky[1], sky[2]],
        display_value(ToneMap::Neutral, 1.0, [0.1, 0.2, 0.4]),
        1
    ));
}

fn floor_and_box(shadow_map_size: u32) -> (Scene, Camera) {
    let scene = Scene {
        materials: vec![Material {
            base_color: [0.6, 0.6, 0.6],
            ..Material::default()
        }],
        meshes: vec![
            Mesh::quad([-5.0, 0.0, 0.0], [10.0, 0.0, 0.0], [0.0, 0.0, -10.0], 0),
            Mesh::cuboid([0.0, 0.5, -4.0], [1.0, 1.0, 1.0], 0),
        ],
        sun: sun_from(
            [1.0, 1.5, 0.0],
            Some(SunShadow {
                center: [0.0, 0.0, -4.0],
                radius: 6.0,
                map_size: shadow_map_size,
            }),
        ),
        environment: Environment {
            ambient: [0.05; 3],
            ..Environment::default()
        },
        ..Scene::default()
    };
    let camera = Camera {
        position: [0.0, 3.0, 2.0],
        pitch: -(3.0f32 / 6.0).atan(),
        ..Camera::default()
    };
    (scene, camera)
}

#[test]
fn the_shadow_of_a_box_is_darker_than_the_lit_floor() {
    let (scene, camera) = floor_and_box(2048);
    let in_shadow = [-0.9, 0.0, -4.0];
    let lit = [-0.9, 0.0, -2.5];
    for quality in [ShadowQuality::Soft, ShadowQuality::Hard] {
        let settings = Settings {
            shadows: quality,
            ..Settings::default()
        };
        let image = render_unbaked(&scene, settings, camera, &format!("shadow-{quality:?}"));
        let dark = luminance(at(&image, &camera, in_shadow));
        let light = luminance(at(&image, &camera, lit));
        assert!(
            dark < 0.5 * light,
            "{quality:?}: shadow {dark}, lit {light}"
        );
    }
    let settings = Settings {
        shadows: ShadowQuality::Off,
        ..Settings::default()
    };
    let image = render_unbaked(&scene, settings, camera, "shadow-off");
    let dark = luminance(at(&image, &camera, in_shadow));
    let light = luminance(at(&image, &camera, lit));
    assert!(
        (dark - light).abs() < 0.05 * light,
        "off: {dark} vs {light}"
    );
}

fn colored_books() -> Vec<BookInstance> {
    let colors = [
        [0.8, 0.05, 0.05],
        [0.05, 0.8, 0.05],
        [0.05, 0.05, 0.8],
        [0.8, 0.8, 0.05],
        [0.05, 0.8, 0.8],
    ];
    colors
        .iter()
        .enumerate()
        .map(|(i, &color)| BookInstance {
            position: [-1.0 + 0.5 * i as f32, 1.5, -3.0],
            size: [0.2, 0.4, 0.2],
            color,
            ..BookInstance::default()
        })
        .collect()
}

fn dominant(c: [u8; 3]) -> usize {
    (0..3).max_by_key(|&i| c[i]).unwrap()
}

#[test]
fn instanced_books_appear_where_their_transforms_put_them() {
    let mut books = colored_books();
    books[3].size = [0.04, 0.4, 0.4];
    books[3].rotation = quat_from_yaw(FRAC_PI_2);
    let scene = Scene {
        books,
        sun: sun_from([0.2, 0.3, 1.0], None),
        ..Scene::default()
    };
    let camera = front_camera();
    let image = render(&scene, Settings::default(), camera, "books");

    for (book, channel) in scene.books.iter().zip([0, 1, 2]) {
        let [x, y, z] = book.position;
        assert_eq!(
            dominant(at(&image, &camera, [x, y, z + 0.1])),
            channel,
            "book at {x}"
        );
    }
    let yellow = at(&image, &camera, [0.65, 1.5, -2.8]);
    assert!(
        yellow[0] > 80 && yellow[1] > 80 && yellow[2] < yellow[0] / 2,
        "turned book: {yellow:?}"
    );
    assert_eq!(at(&image, &camera, [-0.75, 1.5, -2.9]), [0, 0, 0]);
    assert_eq!(at(&image, &camera, [0.0, 1.9, -2.9]), [0, 0, 0]);
}

#[test]
fn a_moved_book_leaves_its_place_and_shows_at_its_new_place() {
    let scene = Scene {
        books: colored_books(),
        sun: sun_from([0.2, 0.3, 1.0], None),
        ..Scene::default()
    };
    let camera = front_camera();
    let mut instance = scene.books[2];
    instance.position = [0.0, 2.1, -3.0];
    instance.rotation = quat_from_yaw(0.5);
    let moved = [MovedBook::new(2, instance)];
    let image = render_moved(&scene, Settings::default(), camera, &moved, "moved-book");
    assert_eq!(at(&image, &camera, [0.0, 1.5, -2.9]), [0, 0, 0]);
    assert_eq!(dominant(at(&image, &camera, [0.0, 2.1, -2.9])), 2);
    assert_eq!(dominant(at(&image, &camera, [-1.0, 1.5, -2.9])), 0);
}

/// A book in the hand shows in front of the room, as in a photograph of a hand that holds
/// a book near a shelf: a solid nearer to the camera than the book (the side of a cupboard
/// when the user stands close to it) does not hide it. On the shelf, the book is hidden as
/// any other.
#[test]
fn a_book_in_the_hand_shows_in_front_of_a_solid_nearer_than_it() {
    let scene = Scene {
        materials: vec![Material {
            base_color: [0.05, 0.6, 0.05],
            roughness: 1.0,
            ..Material::default()
        }],
        meshes: vec![Mesh::quad(
            [-1.0, 0.5, -0.3],
            [2.0, 0.0, 0.0],
            [0.0, 2.0, 0.0],
            0,
        )],
        books: colored_books(),
        sun: sun_from([0.2, 0.3, 1.0], None),
        ..Scene::default()
    };
    let camera = front_camera();
    let mut instance = scene.books[0];
    instance.position = [0.0, 1.5, -0.5];
    instance.size = [0.03, 0.2, 0.14];
    let point = [0.0, 1.5, -0.5];
    for (hand, name, red) in [(1.0, "hand-in-front", true), (0.0, "hand-hidden", false)] {
        let moved = [MovedBook::new(0, instance).in_hand(hand, [0.0, 0.0, 0.2])];
        let image = render_moved(&scene, Settings::default(), camera, &moved, name);
        let c = at(&image, &camera, point);
        assert_eq!(dominant(c) == 0, red, "hand {hand}: {c:?}");
        assert_eq!(dominant(at(&image, &camera, [0.3, 1.5, -0.3])), 1);
    }
}

#[test]
fn an_open_book_shows_its_first_leaf_and_its_board_beside_the_spine() {
    // A red hardcover lies on its back cover under the camera, its head away (-z), its
    // spine to the left (-x): its +x (the front cover) up, +y to -z, +z to -x.
    let scene = Scene {
        books: colored_books(),
        sun: sun_from([0.2, 1.0, 0.3], None),
        ..Scene::default()
    };
    let camera = Camera {
        position: [0.0, 1.6, -3.0],
        pitch: -1.5,
        ..Camera::default()
    };
    let mut instance = scene.books[0];
    instance.size = [0.03, 0.24, 0.16];
    instance.style = ryn_render3d::SpineStyle {
        hardcover: true,
        ..Default::default()
    }
    .bits();
    instance.position = [0.08, 1.0, -3.0];
    instance.rotation = [-0.5, -0.5, 0.5, 0.5];
    let shot = |open: f32, name: &str| {
        let moved = [MovedBook::new(0, instance).opened(open, 0.0)];
        render_moved(&scene, Settings::default(), camera, &moved, name)
    };
    let cover = [0.12, 1.015, -3.0];
    let beyond = [-0.06, 1.0, -3.0];
    let closed = shot(0.0, "book-closed");
    let c = at(&closed, &camera, cover);
    assert!(
        c[0] as u32 > 2 * c[1].max(c[2]) as u32,
        "the closed cover is not red: {c:?}"
    );
    assert_eq!(
        at(&closed, &camera, beyond),
        [0, 0, 0],
        "beside the spine: the background"
    );
    let open = shot(PI + 0.19, "book-open");
    for p in [cover, beyond] {
        let c = at(&open, &camera, p);
        let (hi, lo) = (*c.iter().max().unwrap(), *c.iter().min().unwrap());
        assert!(hi > 40 && (hi - lo) < hi / 2, "not paper at {p:?}: {c:?}");
    }
    let half = shot(FRAC_PI_2, "book-half-open");
    let c = at(&half, &camera, [0.14, 1.012, -3.0]);
    assert!(
        (c[0] as u32) < 2 * c[1].max(c[2]) as u32,
        "the leaf is covered: {c:?}"
    );
}

/// "Read" opens the book on its first printed page (docs/engine/render3d.md, "The open book"):
/// the leaf under the front board shows the title and the author in ink on paper, with wide
/// margins, and the inside of the board shows an endpaper: plain cream for some books, a
/// coloured or patterned paper for others.
#[test]
fn an_open_book_shows_its_title_page_and_its_endpaper() {
    let scene = Scene {
        books: colored_books(),
        sun: sun_from([0.2, 1.0, 0.3], None),
        ..Scene::default()
    };
    #[allow(clippy::approx_constant, reason = "just short of straight down")]
    let camera = Camera {
        position: [0.0, 1.55, -3.0],
        pitch: -1.5707,
        fov_y: 35f32.to_radians(),
        ..Camera::default()
    };
    let mut instance = scene.books[0];
    instance.size = [0.03, 0.24, 0.16];
    instance.position = [0.08, 1.0, -3.0];
    instance.rotation = [-0.5, -0.5, 0.5, 0.5];
    let mut renderer =
        Renderer::with_default_device(&scene, Settings::default()).expect("renderer");
    let mut texts = vec![ryn_render3d::SpineText::default(); scene.books.len()];
    texts[0] = ryn_render3d::SpineText {
        direction: Default::default(),
        title: "The Left Hand of Darkness".into(),
        surname: "Le Guin".into(),
        author: "Ursula K. Le Guin".into(),
        series_number: None,
    };
    let fonts = ryn_render3d::SpineFonts::from_dir(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../ryn-ui/assets/fonts"),
    );
    let _ = renderer.set_spine_texts(texts, fonts, ryn_render3d::SpineAtlasConfig::default());
    let mut shot = |seed: u8| {
        instance.style = ryn_render3d::SpineStyle {
            hardcover: true,
            seed,
            ..Default::default()
        }
        .bits();
        let moved = [MovedBook::new(0, instance).opened(PI + 0.19, 0.0)];
        let image = renderer
            .render_image_settled(
                &Frame {
                    camera,
                    moved_books: &moved,
                },
                2 * W,
                2 * H,
            )
            .expect("render");
        save(&image, &format!("book-title-page-{seed}"));
        image
    };
    let image = shot(0);
    let lums: Vec<f32> = (1..100)
        .flat_map(|i| (1..100).map(move |j| (i, j)))
        .map(|(i, j)| {
            let x = 0.004 + 0.148 * i as f32 / 100.0;
            let z = -3.0 - 0.115 + 0.23 * j as f32 / 100.0;
            luminance(at(&image, &camera, [x, 1.0155, z]))
        })
        .collect();
    let paper = lums.iter().copied().fold(0.0, f32::max);
    let ink = lums.iter().copied().fold(f32::INFINITY, f32::min);
    assert!(paper > 60.0, "the paper of the leaf: {paper}");
    assert!(
        ink < 0.5 * paper,
        "no print on the leaf: {ink} on paper {paper}"
    );
    for j in 1..10 {
        let z = -3.0 - 0.1 + 0.2 * j as f32 / 10.0;
        let c = luminance(at(&image, &camera, [0.15, 1.0155, z]));
        assert!(c > 0.8 * paper, "ink in the margin at {z}: {c}");
    }
    let (mut cream, mut coloured) = (0, 0);
    for seed in 0..16u8 {
        let image = shot(seed * 16 + 3);
        let c = at(&image, &camera, [-0.08, 1.0, -3.0]);
        let (hi, lo) = (
            *c.iter().max().unwrap() as i32,
            *c.iter().min().unwrap() as i32,
        );
        if hi > 60 && hi - lo < hi / 3 {
            cream += 1;
        } else {
            coloured += 1;
        }
    }
    assert!(
        cream >= 3 && coloured >= 3,
        "{cream} cream and {coloured} coloured endpapers of 16"
    );
}

#[test]
fn a_book_that_lies_on_a_table_has_a_soft_shadow_around_it() {
    // A grey table top at 0.98 m, and a book lying on it 1.5 mm over the top, as "Read"
    // lays it down (docs/engine/render3d.md, "The open book").
    let mut scene = Scene {
        books: colored_books(),
        sun: sun_from([0.2, 1.0, 0.3], None),
        ..Scene::default()
    };
    scene.materials.push(Material {
        base_color: [0.5; 3],
        ..Material::default()
    });
    scene
        .meshes
        .push(Mesh::cuboid([0.0, 0.97, -3.0], [1.0, 0.02, 1.0], 0));
    let camera = Camera {
        position: [0.0, 1.6, -3.0],
        pitch: -1.5,
        ..Camera::default()
    };
    let mut instance = scene.books[0];
    instance.size = [0.03, 0.24, 0.16];
    instance.position = [0.08, 0.98 + 0.015 + 0.0015, -3.0];
    instance.rotation = [-0.5, -0.5, 0.5, 0.5];
    let shot = |lying: f32, name: &str| {
        let moved = [MovedBook::new(0, instance).opened(0.0, lying)];
        render_moved(&scene, Settings::default(), camera, &moved, name)
    };
    let without = shot(0.0, "lying-without");
    let with = shot(1.0, "lying-with");
    for p in [[0.17, 0.98, -3.0], [0.08, 0.98, -2.87]] {
        let (a, b) = (
            luminance(at(&without, &camera, p)),
            luminance(at(&with, &camera, p)),
        );
        assert!(b < a * 0.95, "no shadow at {p:?}: {a} → {b}");
    }
    let far = [0.3, 0.98, -3.0];
    assert!(near(at(&without, &camera, far), at(&with, &camera, far), 2));
}

#[test]
fn the_render_scale_keeps_the_picture() {
    let camera = front_camera();
    let full = render(&wall_and_box(), Settings::default(), camera, "scale-1");
    let half = render(
        &wall_and_box(),
        Settings {
            render_scale: 0.5,
            ..Settings::default()
        },
        camera,
        "scale-0.5",
    );
    for p in [[0.0, 1.5, -2.5], [-3.0, 1.5, -6.0], [3.0, 0.5, -6.0]] {
        let (a, b) = (at(&full, &camera, p), at(&half, &camera, p));
        assert!(near(a, b, 3), "{p:?}: {a:?} vs {b:?}");
    }
}

#[test]
fn msaa_smooths_the_edges() {
    let mut box_mesh = Mesh::cuboid([0.0, 0.0, 0.0], [1.0, 1.0, 1.0], 0);
    let (s, c) = (0.4f32).sin_cos();
    for p in &mut box_mesh.positions {
        let [x, y, z] = *p;
        *p = [x * c - y * s, x * s + y * c + 1.5, z - 4.0];
    }
    let scene = Scene {
        materials: vec![Material {
            base_color: [0.0; 3],
            emissive: [1.0; 3],
            ..Material::default()
        }],
        meshes: vec![box_mesh],
        ..Scene::default()
    };
    let between = |image: &Image| {
        (0..H)
            .flat_map(|y| (0..W).map(move |x| (x, y)))
            .filter(|&(x, y)| {
                let v = image.pixel(x, y)[0];
                v > 20 && v < 200
            })
            .count()
    };
    let camera = front_camera();
    let one = render(
        &scene,
        Settings {
            msaa_samples: 1,
            ..Settings::default()
        },
        camera,
        "msaa-1",
    );
    let four = render(
        &scene,
        Settings {
            msaa_samples: 4,
            ..Settings::default()
        },
        camera,
        "msaa-4",
    );
    assert_eq!(between(&one), 0);
    assert!(
        between(&four) > 40,
        "edge pixels with 4× MSAA: {}",
        between(&four)
    );
}

#[test]
fn the_environment_lights_a_surface_with_the_colour_around_it() {
    let scene = |probe: Option<[f32; 3]>| Scene {
        materials: vec![
            Material {
                base_color: [0.9; 3],
                roughness: 0.9,
                ..Material::default()
            },
            Material {
                base_color: [0.0; 3],
                emissive: [0.0, 2.0, 0.0],
                ..Material::default()
            },
        ],
        meshes: vec![
            Mesh::quad([-5.0, 0.0, 0.0], [10.0, 0.0, 0.0], [0.0, 0.0, -10.0], 0),
            Mesh::quad([-5.0, 0.0, -10.0], [10.0, 0.0, 0.0], [0.0, 6.0, 0.0], 1),
        ],
        environment: Environment {
            probe,
            ..Environment::default()
        },
        ..Scene::default()
    };
    let camera = Camera {
        position: [0.0, 1.6, 0.0],
        pitch: -0.3,
        ..Camera::default()
    };
    let floor = [0.0, 0.0, -4.0];
    let dark = at(
        &render_unbaked(&scene(None), Settings::default(), camera, "env-off"),
        &camera,
        floor,
    );
    assert_eq!(dark, [0, 0, 0]);
    let lit = at(
        &render_unbaked(
            &scene(Some([0.0, 1.0, -4.0])),
            Settings::default(),
            camera,
            "env-on",
        ),
        &camera,
        floor,
    );
    assert!(
        lit[1] > 20 && lit[1] > lit[0] + 15 && lit[1] > lit[2] + 15,
        "floor: {lit:?}"
    );
}

#[test]
fn a_base_colour_texture_shows_on_its_mesh() {
    let (r, b) = ([200u8, 30, 30, 255], [30u8, 30, 200, 255]);
    let texture = Texture {
        compressed: None,
        width: 2,
        height: 2,
        rgba: [r, b, b, r].concat(),
        color_space: ryn_render3d::ColorSpace::Srgb,
    };
    let scene = Scene {
        textures: vec![texture],
        materials: vec![Material {
            base_color: [1.0; 3],
            base_color_texture: Some(0),
            ..Material::default()
        }],
        meshes: vec![Mesh::quad(
            [-1.0, 0.5, -3.0],
            [2.0, 0.0, 0.0],
            [0.0, 2.0, 0.0],
            0,
        )],
        sun: sun_from([0.0, 0.0, 1.0], None),
        ..Scene::default()
    };
    let camera = front_camera();
    let image = render(&scene, Settings::default(), camera, "texture");
    assert_eq!(dominant(at(&image, &camera, [-0.5, 2.0, -3.0])), 0);
    assert_eq!(dominant(at(&image, &camera, [0.5, 2.0, -3.0])), 2);
    assert_eq!(dominant(at(&image, &camera, [-0.5, 1.0, -3.0])), 2);
    assert_eq!(dominant(at(&image, &camera, [0.5, 1.0, -3.0])), 0);
}

#[test]
fn a_grey_texture_shows_its_greys() {
    // A grey texture (the brass plates of the 3D library): the GPU keeps one channel of it,
    // and it must still show grey, not red.
    let (dark, light) = ([40u8, 40, 40, 255], [220u8, 220, 220, 255]);
    let texture = Texture {
        compressed: None,
        width: 2,
        height: 2,
        rgba: [dark, light, light, dark].concat(),
        color_space: ryn_render3d::ColorSpace::Srgb,
    };
    let scene = Scene {
        textures: vec![texture],
        materials: vec![Material {
            base_color: [1.0; 3],
            base_color_texture: Some(0),
            ..Material::default()
        }],
        meshes: vec![Mesh::quad(
            [-1.0, 0.5, -3.0],
            [2.0, 0.0, 0.0],
            [0.0, 2.0, 0.0],
            0,
        )],
        sun: sun_from([0.0, 0.0, 1.0], None),
        ..Scene::default()
    };
    let camera = front_camera();
    let image = render(&scene, Settings::default(), camera, "texture-grey");
    let d = at(&image, &camera, [-0.5, 2.0, -3.0]);
    let l = at(&image, &camera, [0.5, 2.0, -3.0]);
    for c in [d, l] {
        assert!(near(c, [c[0]; 3], 2), "{c:?} is not grey");
    }
    assert!(luminance(l) > luminance(d) + 60.0, "{d:?} {l:?}");
}

#[test]
fn a_lamp_lights_its_surroundings() {
    let scene = |kind| Scene {
        materials: vec![Material {
            base_color: [0.7; 3],
            ..Material::default()
        }],
        meshes: vec![Mesh::quad(
            [-5.0, 0.0, 0.0],
            [10.0, 0.0, 0.0],
            [0.0, 0.0, -10.0],
            0,
        )],
        lamps: vec![Lamp {
            position: [0.0, 1.0, -3.0],
            color: [1.0, 0.8, 0.6],
            intensity: 2.0,
            range: 4.0,
            kind,
        }],
        ..Scene::default()
    };
    let camera = Camera {
        position: [0.0, 1.6, 0.0],
        pitch: -0.4,
        ..Camera::default()
    };
    let image = render(
        &scene(LampKind::Point),
        Settings::default(),
        camera,
        "lamp-point",
    );
    let under = at(&image, &camera, [0.0, 0.0, -3.0]);
    let beyond = at(&image, &camera, [3.5, 0.0, -6.0]);
    assert!(
        luminance(under) > 60.0 && under[0] > under[2],
        "under the lamp: {under:?}"
    );
    assert_eq!(beyond, [0, 0, 0], "beyond its range");

    let spot = LampKind::Spot {
        direction: [0.0, -1.0, 0.0],
        inner_angle: 0.3,
        outer_angle: 0.4,
    };
    let image = render(&scene(spot), Settings::default(), camera, "lamp-spot");
    assert!(luminance(at(&image, &camera, [0.0, 0.0, -3.0])) > 60.0);
    assert_eq!(at(&image, &camera, [1.2, 0.0, -3.0]), [0, 0, 0]);
}

#[test]
fn books_outside_the_view_are_not_drawn() {
    let books: Vec<BookInstance> = (0..2000)
        .map(|i| BookInstance {
            position: [0.0, 1.5, -3.0 - 0.05 * i as f32],
            ..BookInstance::default()
        })
        .collect();
    let scene = Scene {
        books,
        ..Scene::default()
    };
    let mut renderer = Renderer::with_default_device(&scene, Settings::default()).unwrap();
    let ahead = front_camera();
    renderer
        .render_image(
            &Frame {
                camera: ahead,
                moved_books: &[],
            },
            W,
            H,
        )
        .unwrap();
    assert_eq!(renderer.last_stats().drawn_books, 2000);
    let behind = Camera { yaw: PI, ..ahead };
    renderer
        .render_image(
            &Frame {
                camera: behind,
                moved_books: &[],
            },
            W,
            H,
        )
        .unwrap();
    assert_eq!(renderer.last_stats().drawn_books, 0);
}

#[test]
fn markers_and_contact_shadows_outside_the_view_or_too_small_to_see_are_not_drawn() {
    let books: Vec<BookInstance> = (0..2000)
        .map(|i| BookInstance {
            position: [0.0, 1.5, -3.0 - 0.05 * i as f32],
            flags: 2,
            ..BookInstance::default()
        })
        .collect();
    let scene = Scene {
        books,
        ..Scene::default()
    };
    let mut renderer = Renderer::with_default_device(&scene, Settings::default()).unwrap();
    let mut draw = |camera: Camera| {
        renderer
            .render_image(
                &Frame {
                    camera,
                    moved_books: &[],
                },
                W,
                H,
            )
            .unwrap();
        renderer.last_stats()
    };
    // A slip sticks out 2 cm: at this size of the picture it covers half a pixel 7.7 m
    // away. The first chunk of 256 books (3 to 15.8 m) holds the books within that reach.
    let ahead = draw(front_camera());
    assert_eq!(ahead.drawn_books, 2000);
    assert_eq!(ahead.drawn_markers, 256, "{ahead:?}");
    assert_eq!(ahead.drawn_contacts, 256, "{ahead:?}");
    let behind = draw(Camera {
        yaw: PI,
        ..front_camera()
    });
    assert_eq!(behind.drawn_markers, 0, "{behind:?}");
    assert_eq!(behind.drawn_contacts, 0, "{behind:?}");
}

#[cfg(target_os = "macos")]
#[test]
fn the_pixel_buffer_ring_gives_three_buffers_in_turn() {
    use core_foundation::base::TCFType;
    let mut ring = PixelBufferRing::new(64, 32).unwrap();
    let ids: Vec<_> = (0..6)
        .map(|_| ring.next_buffer().as_concrete_TypeRef() as usize)
        .collect();
    assert_ne!(ids[0], ids[1]);
    assert_ne!(ids[1], ids[2]);
    assert_ne!(ids[0], ids[2]);
    assert_eq!(ids[0..3], ids[3..6]);
    assert_eq!(ring.next_buffer().get_width(), 64);
}

#[cfg(target_os = "macos")]
fn encode_clock() -> f64 {
    use std::sync::OnceLock;
    static START: OnceLock<std::time::Instant> = OnceLock::new();
    START
        .get_or_init(std::time::Instant::now)
        .elapsed()
        .as_secs_f64()
        * 1000.0
}

/// The clock of the CPU cost of an encode, in milliseconds: the CPU time of this thread on
/// Linux and Windows (`ryn_test_rules::cpu`). Lavapipe and WARP draw the frames before on
/// the same CPUs, so the wall time of an encode also counts the time that the thread waits
/// for a CPU.
#[cfg(not(target_os = "macos"))]
fn encode_clock() -> f64 {
    ryn_test_rules::cpu::thread_cpu_time().as_secs_f64() * 1000.0
}

#[test]
fn a_frame_of_sixty_thousand_books_costs_little_cpu() {
    let mut books = Vec::with_capacity(60_000);
    for i in 0..60_000u32 {
        let bay = i / 200;
        let shelf = (i % 200) / 28;
        let slot = i % 28;
        books.push(BookInstance {
            position: [
                (bay % 40) as f32 * 0.9 + slot as f32 * 0.03,
                0.3 + shelf as f32 * 0.3,
                -2.0 - (bay / 40) as f32 * 1.5,
            ],
            color: [0.1 + 0.8 * ((i * 37) % 100) as f32 / 100.0, 0.3, 0.2],
            ..BookInstance::default()
        });
    }
    let scene = Scene {
        books,
        sun: sun_from([0.3, 1.0, 0.5], None),
        ..Scene::default()
    };
    let mut renderer = Renderer::with_default_device(&scene, Settings::default()).unwrap();
    let mut camera = Camera {
        position: [10.0, 1.6, 0.0],
        ..Camera::default()
    };
    let queue = renderer.device().new_command_queue();
    let mut ring = PixelBufferRing::new(1920, 1080).unwrap();
    let mut cpu = Vec::new();
    let start_all = std::time::Instant::now();
    for i in 0..60 {
        camera.yaw = 0.01 * i as f32;
        let command_buffer = queue.new_command_buffer();
        let start = encode_clock();
        renderer
            .encode_frame(
                command_buffer,
                ring.next_buffer(),
                &Frame {
                    camera,
                    moved_books: &[],
                },
            )
            .unwrap();
        cpu.push(encode_clock() - start);
        command_buffer.commit();
        if i == 59 {
            command_buffer.wait_until_completed();
        }
    }
    let total = start_all.elapsed().as_secs_f64() * 1000.0;
    // The first frame also encodes the shadow map and the environment.
    let mut steady = cpu[1..].to_vec();
    steady.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let median = steady[steady.len() / 2];
    println!(
        "60,000 books, 1920 × 1080: CPU encode median {median:.3} ms, max {:.3} ms (first frame {:.2} ms); 60 frames in {total:.1} ms; {} books drawn",
        steady[steady.len() - 1],
        cpu[0],
        renderer.last_stats().drawn_books
    );
    // The limit is the limit of a real GPU: the driver of a VM spends more CPU on a command.
    if !renderer.capabilities().device_name.contains("Paravirtual") {
        assert!(median < 2.0, "CPU encode {median} ms");
    }
}

#[test]
fn updated_books_show_their_new_colour_place_and_marker() {
    let scene = Scene {
        books: colored_books(),
        sun: sun_from([0.2, 0.3, 1.0], None),
        ..Scene::default()
    };
    let camera = front_camera();
    let mut renderer = Renderer::with_default_device(&scene, Settings::default()).unwrap();
    let frame = Frame {
        camera,
        moved_books: &[],
    };
    let before = renderer.render_image(&frame, W, H).unwrap();
    assert_eq!(dominant(at(&before, &camera, [-1.0, 1.5, -2.9])), 0);
    let mut blue = scene.books[0];
    blue.color = [0.05, 0.05, 0.8];
    let mut up = scene.books[1];
    up.position[1] += 0.3;
    up.flags = ryn_render3d::Marker::PaperSlip.bits();
    renderer.update_books(&[(0, blue), (1, up)]).unwrap();
    let after = renderer.render_image(&frame, W, H).unwrap();
    save(&after, "books-updated");
    assert_eq!(dominant(at(&after, &camera, [-1.0, 1.5, -2.9])), 2);
    assert_eq!(dominant(at(&after, &camera, [-0.5, 1.9, -2.9])), 1);
    assert_eq!(at(&after, &camera, [-0.5, 1.35, -2.9]), [0, 0, 0]);
    assert!(renderer.update_books(&[(99, blue)]).is_err());
}

#[test]
fn more_than_eight_lamps_light_their_own_surroundings() {
    let lamps = (0..12)
        .map(|i| Lamp {
            position: [0.0, 0.8, -2.0 - 2.0 * i as f32],
            color: [1.0, 0.8, 0.6],
            intensity: 1.5,
            range: 1.6,
            kind: LampKind::Point,
        })
        .collect();
    let scene = Scene {
        materials: vec![Material {
            base_color: [0.7; 3],
            ..Material::default()
        }],
        meshes: vec![Mesh::quad(
            [-3.0, 0.0, 0.0],
            [6.0, 0.0, 0.0],
            [0.0, 0.0, -30.0],
            0,
        )],
        lamps,
        ..Scene::default()
    };
    let camera = Camera {
        position: [0.0, 1.6, -15.0],
        pitch: -0.5,
        ..Camera::default()
    };
    for (baked, name) in [(false, "lamps-12"), (true, "lamps-12-baked")] {
        let image = if baked {
            render(&scene, Settings::default(), camera, name)
        } else {
            render_unbaked(&scene, Settings::default(), camera, name)
        };
        for k in [8, 9, 10, 11] {
            let under = at(&image, &camera, [0.0, 0.0, -2.0 - 2.0 * k as f32]);
            assert!(luminance(under) > 40.0, "{name}: lamp {k}: {under:?}");
        }
    }
}

#[test]
fn a_frame_with_fewer_lamps_lights_only_the_nearest() {
    // The lowest detail of the adaptive quality: the frame lights 4 lamps, not 8.
    let lamps = (0..12)
        .map(|i| Lamp {
            position: [0.0, 0.8, -2.0 - 2.0 * i as f32],
            color: [1.0, 0.8, 0.6],
            intensity: 1.5,
            range: 1.6,
            kind: LampKind::Point,
        })
        .collect();
    let scene = Scene {
        materials: vec![Material {
            base_color: [0.7; 3],
            ..Material::default()
        }],
        meshes: vec![Mesh::quad(
            [-3.0, 0.0, 0.0],
            [6.0, 0.0, 0.0],
            [0.0, 0.0, -30.0],
            0,
        )],
        lamps,
        ..Scene::default()
    };
    let camera = Camera {
        position: [0.0, 1.6, -15.0],
        pitch: -0.5,
        ..Camera::default()
    };
    let settings = Settings {
        max_lamps: 4,
        ..Settings::default()
    };
    let image = render_unbaked(&scene, settings, camera, "lamps-4");
    // The nearest lamps (6 to 9 or 10) light the floor; lamp 11 does not. With 8 lamps it
    // does (`more_than_eight_lamps_light_their_own_surroundings`).
    for k in [8, 9] {
        let under = at(&image, &camera, [0.0, 0.0, -2.0 - 2.0 * k as f32]);
        assert!(luminance(under) > 40.0, "lamp {k}: {under:?}");
    }
    let under = at(&image, &camera, [0.0, 0.0, -24.0]);
    assert!(luminance(under) < 5.0, "lamp 11: {under:?}");
}

#[test]
fn the_adaptive_quality_lowers_the_detail_on_a_slow_gpu_and_raises_it_again() {
    let mut renderer = Renderer::with_default_device(&wall_and_box(), Settings::default()).unwrap();
    let queue = renderer.device().new_command_queue();
    let mut ring = PixelBufferRing::new(320, 200).unwrap();
    let mut run = |renderer: &mut Renderer, frames: usize| {
        for _ in 0..frames {
            let cb = queue.new_command_buffer();
            renderer
                .encode_frame(
                    cb,
                    ring.next_buffer(),
                    &Frame {
                        camera: front_camera(),
                        moved_books: &[],
                    },
                )
                .unwrap();
            cb.commit();
            cb.wait_until_completed();
        }
    };
    // A budget that no frame keeps: the detail falls to the lowest level.
    renderer.set_adaptive_quality(Some(ryn_render3d::AdaptiveQuality {
        frame_budget_ms: 0.0001,
        ..Default::default()
    }));
    run(&mut renderer, 60);
    let low = renderer.quality_state().unwrap();
    assert_eq!(low.shadows, ShadowQuality::Off, "{low:?}");
    assert_eq!(
        low.render_scale,
        ryn_render3d::AdaptiveQuality::default().min_render_scale,
        "{low:?}"
    );
    // A budget that every frame keeps: the detail rises again, one level at a time. On
    // Linux the time of a frame runs from its submission to its completion, and the other
    // tests of this binary share the queue of lavapipe: under Rosetta a frame can take more
    // than the 800 ms that a rise needs (one run of 2026-10-24 stayed at level 1).
    let keeps = if cfg!(target_os = "macos") {
        1000.0
    } else {
        60_000.0
    };
    renderer.set_adaptive_quality(Some(ryn_render3d::AdaptiveQuality {
        frame_budget_ms: keeps,
        ..Default::default()
    }));
    run(&mut renderer, 10);
    let level = renderer.quality_state().unwrap().level;
    assert!(level > 0 && level < low.level + 1, "{level}");
    // The first frame of a renderer (the shadow map, the environment) does not count. A
    // frame feeds the controller when the next frame is encoded: after two frames, only the
    // first frame could have counted, and with a budget that no frame keeps, it would have
    // lowered the detail. (A budget of 120 Hz depends on the load of the GPU: the other
    // tests of this binary render at the same time.)
    let mut fresh = Renderer::with_default_device(&wall_and_box(), Settings::default()).unwrap();
    fresh.set_light_bake(LightBake {
        enabled: false,
        ..LightBake::default()
    });
    fresh.set_adaptive_quality(Some(ryn_render3d::AdaptiveQuality {
        frame_budget_ms: 0.0001,
        ..Default::default()
    }));
    run(&mut fresh, 2);
    assert_eq!(fresh.quality_state().unwrap().level, 0);
    run(&mut fresh, 10);
    assert!(fresh.quality_state().unwrap().level > 0);
    run(&mut renderer, 1500);
    assert_eq!(renderer.quality_state().unwrap().level, 0);
}
