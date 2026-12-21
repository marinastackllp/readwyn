//! Offscreen renders of the spine image atlas (docs/engine/render3d.md, "The spine image atlas")
//! and of the cover image of a moved book ("The book taken out"). Offscreen rendering opens
//! no window, so these tests run on the host (Metal) and in the Linux VM (wgpu).
//!
//! Set `RYN_RENDER3D_OUT` to a folder to keep the images of the tests as PNG files.

use std::{
    collections::HashMap,
    f32::consts::FRAC_PI_2,
    sync::{Arc, Mutex},
    thread::ThreadId,
    time::Duration,
};

use ryn_render3d::{
    BookInstance, Camera, ColorSpace, Environment, Frame, Image, Ink, MovedBook, Renderer, Scene,
    Settings, SpineAtlasConfig, SpineDirection, SpineFonts, SpineImage, SpineImageKind,
    SpineImages, SpineStyle, SpineText, Sun, Texture, math::quat_from_yaw,
};

const W: u32 = 480;
const H: u32 = 360;

fn save(image: &Image, name: &str) {
    if let Ok(dir) = std::env::var("RYN_RENDER3D_OUT") {
        let _ = std::fs::create_dir_all(&dir);
        image
            .save_png(&std::path::Path::new(&dir).join(format!("spine-images-{name}.png")))
            .unwrap();
    }
}

fn fonts() -> SpineFonts {
    SpineFonts::from_dir(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../ryn-ui/assets/fonts"),
    )
}

fn at(image: &Image, camera: &Camera, p: [f32; 3]) -> [u8; 3] {
    let [x, y] = camera
        .project(p, image.width, image.height)
        .expect("in front of the camera");
    let p = image.pixel(x as u32, y as u32);
    [p[0], p[1], p[2]]
}

fn luminance(c: [u8; 3]) -> f32 {
    0.2126 * c[0] as f32 + 0.7152 * c[1] as f32 + 0.0722 * c[2] as f32
}

fn camera() -> Camera {
    Camera {
        position: [0.0, 1.5, 0.0],
        ..Camera::default()
    }
}

fn lit(books: Vec<BookInstance>) -> Scene {
    Scene {
        books,
        sun: Some(Sun {
            direction: [0.15, 0.35, 1.0],
            color: [1.0; 3],
            intensity: 3.0,
            shadow: None,
        }),
        environment: Environment {
            ambient: [0.25; 3],
            ..Environment::default()
        },
        ..Scene::default()
    }
}

fn book(z: f32) -> BookInstance {
    BookInstance {
        position: [0.0, 1.5, z],
        size: [0.03, 0.2, 0.15],
        color: [0.25, 0.25, 0.25],
        band_color: [0.8, 0.65, 0.05],
        roughness: 0.8,
        style: SpineStyle {
            ink: Ink::Light,
            bands: ryn_render3d::Bands::Head,
            ..SpineStyle::default()
        }
        .bits(),
        ..BookInstance::default()
    }
}

fn text() -> SpineText {
    SpineText {
        title: "Winter Harbour".into(),
        surname: "Lindqvist".into(),
        ..SpineText::default()
    }
}

fn texture(w: u32, h: u32, pixel: impl Fn(u32, u32) -> [u8; 3]) -> Texture {
    let mut rgba = Vec::new();
    for y in 0..h {
        for x in 0..w {
            let [r, g, b] = pixel(x, y);
            rgba.extend_from_slice(&[r, g, b, 255]);
        }
    }
    Texture::rgba(w, h, rgba, ColorSpace::Srgb)
}

fn halves(top: [u8; 3], bottom: [u8; 3]) -> Texture {
    texture(64, 512, |_, y| if y < 256 { top } else { bottom })
}

#[derive(Default)]
struct Source {
    images: HashMap<u32, SpineImage>,
    calls: Mutex<Vec<(ThreadId, usize)>>,
    delay: Duration,
}

impl SpineImages for Source {
    fn images(&self, books: &[u32]) -> Vec<Option<SpineImage>> {
        std::thread::sleep(self.delay);
        self.calls
            .lock()
            .unwrap()
            .push((std::thread::current().id(), books.len()));
        books.iter().map(|b| self.images.get(b).cloned()).collect()
    }
}

fn source(images: impl IntoIterator<Item = (u32, SpineImage)>) -> Arc<Source> {
    Arc::new(Source {
        images: images.into_iter().collect(),
        ..Source::default()
    })
}

fn spine_image(kind: SpineImageKind, image: Texture, panel: Option<[f32; 3]>) -> SpineImage {
    SpineImage {
        kind,
        image,
        ink: [0.01, 0.01, 0.01],
        panel,
    }
}

fn renderer(
    books: Vec<BookInstance>,
    texts: Vec<SpineText>,
    source: Option<Arc<Source>>,
) -> Renderer {
    let mut renderer = Renderer::with_default_device(&lit(books), Settings::default()).unwrap();
    renderer.set_spine_images(source.map(|s| s as Arc<dyn SpineImages>));
    renderer
        .set_spine_texts(texts, fonts(), SpineAtlasConfig::default())
        .unwrap();
    renderer
}

fn settled(renderer: &mut Renderer, camera: Camera, name: &str) -> Image {
    let image = renderer
        .render_image_settled(
            &Frame {
                camera,
                moved_books: &[],
            },
            W,
            H,
        )
        .unwrap();
    save(&image, name);
    image
}

fn dark_pixels(image: &Image, camera: &Camera, z: f32, limit: f32) -> usize {
    let [x0, y0] = camera.project([-0.012, 1.585, z + 0.075], W, H).unwrap();
    let [x1, y1] = camera.project([0.012, 1.415, z + 0.075], W, H).unwrap();
    (y0 as u32..y1 as u32)
        .flat_map(|y| (x0 as u32..x1 as u32).map(move |x| (x, y)))
        .filter(|&(x, y)| {
            let p = image.pixel(x, y);
            luminance([p[0], p[1], p[2]]) < limit
        })
        .count()
}

const PINK: [u8; 3] = [240, 180, 180];
const MINT: [u8; 3] = [180, 230, 180];

#[test]
fn a_printed_spine_shows_its_image_and_no_title() {
    let camera = camera();
    let z = -0.475;
    let printed = spine_image(SpineImageKind::Printed, halves(PINK, MINT), None);
    let mut r = renderer(vec![book(z)], vec![text()], Some(source([(0, printed)])));
    let image = settled(&mut r, camera, "printed");
    for y in [1.585, 1.55] {
        let c = at(&image, &camera, [-0.008, y, z + 0.075]);
        assert!(c[0] > c[1] + 20 && c[2] > 100, "head at {y}: {c:?}");
    }
    let c = at(&image, &camera, [-0.008, 1.45, z + 0.075]);
    assert!(c[1] > c[0] + 15 && c[1] > c[2] + 15, "tail: {c:?}");
    // No title: the image has its own.
    let dark = dark_pixels(&image, &camera, z, 160.0);
    assert!(dark < 5, "{dark} dark pixels");
    assert_eq!(r.spine_status().images_uploaded, 1);
}

#[test]
fn a_ground_shows_its_image_with_the_title_over_it_in_its_ink() {
    let camera = camera();
    let z = -0.475;
    let ground = spine_image(SpineImageKind::Ground, halves(PINK, MINT), None);
    let mut r = renderer(vec![book(z)], vec![text()], Some(source([(0, ground)])));
    let image = settled(&mut r, camera, "ground");
    let c = at(&image, &camera, [-0.013, 1.58, z + 0.075]);
    assert!(c[0] > c[1] + 20, "head: {c:?}");
    let c = at(&image, &camera, [-0.013, 1.43, z + 0.075]);
    assert!(c[1] > c[0] + 15, "tail: {c:?}");
    let dark = dark_pixels(&image, &camera, z, 160.0);
    assert!(dark > 60, "{dark} dark pixels");

    let mut plain = renderer(vec![book(z)], vec![text()], None);
    let image = settled(&mut plain, camera, "no-source");
    let dark = dark_pixels(&image, &camera, z, 30.0);
    assert!(dark < 5, "{dark} dark pixels without a source");
    assert_eq!(plain.spine_status().images_uploaded, 0);
}

#[test]
fn a_busy_ground_has_a_panel_behind_the_title() {
    let camera = camera();
    let z = -0.475;
    let stripes = texture(64, 512, |_, y| {
        if (y / 8) % 2 == 0 {
            [20, 20, 20]
        } else {
            [235, 235, 235]
        }
    });
    let red = |panel| {
        let mut ground = spine_image(SpineImageKind::Ground, stripes.clone(), panel);
        ground.ink = [0.9, 0.9, 0.9];
        let mut r = renderer(vec![book(z)], vec![text()], Some(source([(0, ground)])));
        let image = settled(
            &mut r,
            camera,
            if panel.is_some() { "panel" } else { "stripes" },
        );
        let [x0, y0] = camera.project([-0.014, 1.595, z + 0.075], W, H).unwrap();
        let [x1, y1] = camera.project([0.014, 1.405, z + 0.075], W, H).unwrap();
        (y0 as u32..y1 as u32)
            .flat_map(|y| (x0 as u32..x1 as u32).map(move |x| (x, y)))
            .filter(|&(x, y)| {
                let p = image.pixel(x, y);
                p[0] as u32 > 2 * p[1] as u32 + 20 && p[0] > 80
            })
            .count()
    };
    let with = red(Some([0.45, 0.02, 0.02]));
    let without = red(None);
    assert!(
        with > 300 && without < 5,
        "red pixels: {with} with, {without} without"
    );
}

#[test]
fn the_spine_at_five_and_a_half_metres_mixes_the_image_and_the_far_colour() {
    let z = -10.0;
    let printed = spine_image(
        SpineImageKind::Printed,
        halves([220, 20, 20], [20, 20, 220]),
        None,
    );
    let mut r = renderer(vec![book(z)], vec![text()], Some(source([(0, printed)])));
    let spine = z + 0.075;
    let mut contrast = |d: f32, name: &str| {
        let camera = Camera {
            position: [0.0, 1.5, spine + d],
            fov_y: 10f32.to_radians(),
            ..Camera::default()
        };
        let image = settled(&mut r, camera, name);
        let top = at(&image, &camera, [0.0, 1.56, spine]);
        let bottom = at(&image, &camera, [0.0, 1.44, spine]);
        (top[0] as f32 - bottom[0] as f32, top, bottom)
    };
    let (near, ..) = contrast(4.5, "fade-near");
    let (mid, ..) = contrast(5.5, "fade-mid");
    let (far, top, bottom) = contrast(7.0, "fade-far");
    assert!(near > 100.0, "near: {near}");
    assert!(
        mid > 0.2 * near && mid < 0.8 * near,
        "at 5.5 m: {mid} of {near}"
    );
    assert!(far.abs() < 0.1 * near, "far: {far}");
    // The far colour is the mean of the image: purple, not the grey of the scene.
    for c in [top, bottom] {
        assert!(c[0] > c[1] + 20 && c[2] > c[1] + 20, "far colour: {c:?}");
    }
}

#[test]
fn a_blank_spine_has_no_print_far_away() {
    let z = -9.0;
    let mut light = book(z);
    light.size = [0.04, 0.2, 0.15];
    light.color = [0.7, 0.62, 0.45];
    light.band_color = [0.02, 0.02, 0.02];
    light.style = SpineStyle {
        ink: Ink::Dark,
        ..SpineStyle::default()
    }
    .bits();
    let camera = Camera {
        position: [0.0, 1.54, 0.0],
        fov_y: 6f32.to_radians(),
        ..Camera::default()
    };
    let shade = |direction| {
        let texts = vec![SpineText {
            direction,
            ..text()
        }];
        let mut r = renderer(vec![light], texts, None);
        let image = settled(&mut r, camera, &format!("far-{direction:?}"));
        let mut sum = 0.0;
        for dy in [-0.02, 0.0, 0.02] {
            sum += luminance(at(&image, &camera, [0.0, 1.54 + dy, z + 0.075]));
        }
        sum / 3.0
    };
    let printed = shade(SpineDirection::TopToBottom);
    let blank = shade(SpineDirection::Blank);
    assert!(
        blank > printed * 1.05,
        "blank {blank}, with print {printed}"
    );
}

fn cover_render(image: Texture, name: &str) -> (Image, Camera, Renderer) {
    let camera = camera();
    let mut instance = book(-2.0);
    instance.position = [0.0, 1.5, -0.5];
    instance.rotation = quat_from_yaw(-FRAC_PI_2);
    let moved = [MovedBook::new(0, instance)];
    let mut r = renderer(vec![book(-2.0)], vec![text()], None);
    assert!(!r.has_cover_image(0));
    r.set_cover(0, Some(image));
    assert!(r.has_cover_image(0));
    let frame = Frame {
        camera,
        moved_books: &moved,
    };
    let image = r.render_image_settled(&frame, W, H).unwrap();
    save(&image, name);
    (image, camera, r)
}

fn is_green(c: [u8; 3]) -> bool {
    c[1] > c[0] + 60 && c[1] > c[2] + 60
}

#[test]
fn a_moved_book_shows_its_cover_cropped_at_the_centre_and_not_stretched() {
    // A wide cover (2:1) on a board of 3:4: red, green, and blue thirds; the board shows
    // only the green middle.
    let wide = texture(400, 200, |x, _| match x {
        0..100 => [220, 30, 30],
        100..300 => [30, 200, 30],
        _ => [30, 30, 220],
    });
    let (image, camera, mut r) = cover_render(wide, "cover-wide");
    for x in [-0.068, -0.04, 0.0, 0.04, 0.068] {
        let c = at(&image, &camera, [x, 1.5, -0.485]);
        assert!(is_green(c), "across at {x}: {c:?}");
    }
    let tall = texture(100, 400, |_, y| match y {
        0..100 => [220, 30, 30],
        100..300 => [30, 200, 30],
        _ => [30, 30, 220],
    });
    let (image, camera, _) = cover_render(tall, "cover-tall");
    for y in [1.592, 1.55, 1.5, 1.45, 1.408] {
        let c = at(&image, &camera, [0.0, y, -0.485]);
        assert!(is_green(c), "along at {y}: {c:?}");
    }
    r.set_cover(0, None);
    assert!(!r.has_cover_image(0));
}

#[test]
fn the_image_atlas_takes_at_most_70_mb() {
    let images = source([]);
    let with = renderer(vec![book(-0.475)], vec![text()], Some(images));
    let without = renderer(vec![book(-0.475)], vec![text()], None);
    let (s, n) = (with.spine_status(), without.spine_status());
    println!(
        "the title atlas: {:.1} MB; the image atlas: {:.1} MB",
        s.title_atlas_bytes as f64 / 1e6,
        s.image_atlas_bytes as f64 / 1e6
    );
    assert!(
        s.image_atlas_bytes > 60_000_000 && s.image_atlas_bytes <= 70_000_000,
        "{}",
        s.image_atlas_bytes
    );
    assert_eq!(n.image_atlas_bytes, 0);
    assert!(n.title_atlas_bytes > 60_000_000);
}

#[test]
fn the_worker_asks_the_source_in_batches_beside_the_frames() {
    let camera = camera();
    let books: Vec<BookInstance> = (0..12)
        .map(|i| {
            let mut b = book(-0.475);
            b.position[0] = (i as f32 - 5.5) * 0.031;
            b
        })
        .collect();
    let texts = vec![text(); books.len()];
    let images = source((0..12).map(|i| {
        (
            i,
            spine_image(SpineImageKind::Ground, halves(PINK, MINT), None),
        )
    }));
    let mut r = renderer(books, texts, Some(images.clone()));
    settled(&mut r, camera, "batches");
    let calls = images.calls.lock().unwrap().clone();
    let status = r.spine_status();
    println!(
        "{} spines with images in {} calls: {:.2} ms each on the worker",
        status.drawn,
        calls.len(),
        status.draw_ms / status.drawn.max(1) as f64
    );
    let asked: usize = calls.iter().map(|c| c.1).sum();
    assert!(!calls.is_empty());
    assert!(calls.iter().all(|c| c.0 != std::thread::current().id()));
    assert!(calls.iter().all(|c| c.1 <= 32), "{calls:?}");
    assert_eq!(asked as u64, status.drawn);
    assert_eq!(status.image_batches, calls.len() as u64);
    assert_eq!(status.images_uploaded, status.uploaded);
    assert!(status.uploaded >= 10, "{status:?}");
}

/// The jobs of a source that goes away are stale when they come back. An upload pass with
/// only stale jobs must encode no blit pass: the paravirtual Metal driver of a VM aborts on
/// an encoder without a command (a recorded run of 60,000 books in the VM, 2026-11-06).
#[test]
fn a_pass_of_only_stale_spines_encodes_no_upload() {
    let camera = camera();
    let books: Vec<BookInstance> = (0..12)
        .map(|i| {
            let mut b = book(-0.475);
            b.position[0] = (i as f32 - 5.5) * 0.031;
            b
        })
        .collect();
    let texts = vec![text(); books.len()];
    let slow = Arc::new(Source {
        delay: Duration::from_millis(250),
        ..Source::default()
    });
    let mut r = renderer(books, texts, Some(slow));
    let frame = Frame {
        camera,
        moved_books: &[],
    };
    r.render_image(&frame, W, H).unwrap();
    assert!(r.spine_status().in_flight > 0, "{:?}", r.spine_status());
    // Every job in flight is stale now, and no job of the new state is done yet.
    r.set_spine_images(None);
    std::thread::sleep(Duration::from_millis(600));
    r.render_image(&frame, W, H).unwrap();
    let status = r.spine_status();
    assert!(status.drawn > 0, "the stale jobs came back: {status:?}");
    assert_eq!(status.empty_upload_passes, 0, "{status:?}");
}

/// A spine with an image copies into both atlases, so it counts twice against the uploads
/// of a frame: in a long glide, the frames keep the cost of the uploads of titles alone.
#[test]
fn a_spine_with_an_image_counts_twice_against_the_uploads_of_a_frame() {
    let camera = camera();
    let books: Vec<BookInstance> = (0..12)
        .map(|i| {
            let mut b = book(-0.475);
            b.position[0] = (i as f32 - 5.5) * 0.031;
            b
        })
        .collect();
    let images = source((0..12).map(|i| {
        (
            i,
            spine_image(SpineImageKind::Ground, halves(PINK, MINT), None),
        )
    }));
    let mut r = Renderer::with_default_device(&lit(books), Settings::default()).unwrap();
    r.set_spine_images(Some(images as Arc<dyn SpineImages>));
    r.set_spine_texts(
        vec![text(); 12],
        fonts(),
        SpineAtlasConfig {
            uploads_per_frame: 4,
            ..SpineAtlasConfig::default()
        },
    )
    .unwrap();
    let frame = Frame {
        camera,
        moved_books: &[],
    };
    r.render_image(&frame, W, H).unwrap();
    std::thread::sleep(Duration::from_millis(500));
    r.render_image(&frame, W, H).unwrap();
    let status = r.spine_status();
    assert_eq!(status.uploaded, 2, "{status:?}");
    assert_eq!(status.images_uploaded, 2, "{status:?}");
}
