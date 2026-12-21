//! Offscreen renders of the spine shader, the markers, the spine-title atlas, and the cover
//! of a moved book (docs/engine/render3d.md, "Books"). Offscreen Metal rendering opens no window,
//! so these tests run on the host.
//!
//! Set `RYN_RENDER3D_OUT` to a folder to keep the images of the tests as PNG files.

use std::f32::consts::FRAC_PI_2;

use ryn_render3d::{
    Bands, BookInstance, Camera, CoverMaterial, Environment, Frame, Image, Ink, Marker, Material,
    Mesh, MovedBook, Renderer, Scene, Settings, SpineAtlasConfig, SpineFonts, SpineStyle,
    SpineText, Sun, Texture, math::quat_from_yaw,
};

const W: u32 = 480;
const H: u32 = 360;

fn save(image: &Image, name: &str) {
    if let Ok(dir) = std::env::var("RYN_RENDER3D_OUT") {
        let _ = std::fs::create_dir_all(&dir);
        image
            .save_png(&std::path::Path::new(&dir).join(format!("spines-{name}.png")))
            .unwrap();
    }
}

fn fonts() -> SpineFonts {
    SpineFonts::from_dir(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../ryn-ui/assets/fonts"),
    )
}

fn rgb(image: &Image, x: f32, y: f32) -> [u8; 3] {
    let p = image.pixel(x as u32, y as u32);
    [p[0], p[1], p[2]]
}

fn at(image: &Image, camera: &Camera, p: [f32; 3]) -> [u8; 3] {
    let [x, y] = camera
        .project(p, image.width, image.height)
        .expect("in front of the camera");
    rgb(image, x, y)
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

fn book(style: SpineStyle, marker: Marker) -> BookInstance {
    BookInstance {
        position: [0.0, 1.5, -0.475],
        size: [0.03, 0.2, 0.15],
        color: [0.03, 0.05, 0.25],
        band_color: [0.8, 0.65, 0.05],
        roughness: 0.7,
        style: style.bits(),
        flags: marker.bits(),
        ..BookInstance::default()
    }
}

fn render(scene: &Scene, camera: Camera, name: &str) -> Image {
    let mut renderer = Renderer::with_default_device(scene, Settings::default()).unwrap();
    let image = renderer
        .render_image(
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

fn is_band(c: [u8; 3]) -> bool {
    c[0] > 90 && c[1] > 60 && c[2] < c[1] / 2
}

fn is_cover(c: [u8; 3]) -> bool {
    c[2] > c[0] + 20 && c[2] > c[1]
}

#[test]
fn bands_appear_at_their_height() {
    let camera = camera();
    let spine_z = -0.4;
    // The block at the head is min(34 mm, 15 % of 200 mm) = 30 mm long.
    let head = SpineStyle {
        bands: Bands::Head,
        ..SpineStyle::default()
    };
    let image = render(&lit(vec![book(head, Marker::None)]), camera, "bands-head");
    let top = 1.6;
    assert!(is_band(at(&image, &camera, [0.0, top - 0.015, spine_z])));
    assert!(is_band(at(&image, &camera, [0.0, top - 0.026, spine_z])));
    assert!(is_cover(at(&image, &camera, [0.0, top - 0.036, spine_z])));
    assert!(is_cover(at(&image, &camera, [0.0, 1.43, spine_z])));

    // Head and tail: min(24 mm, 11 % of 200 mm) = 22 mm at each end.
    let both = SpineStyle {
        bands: Bands::HeadTail,
        ..SpineStyle::default()
    };
    let image = render(
        &lit(vec![book(both, Marker::None)]),
        camera,
        "bands-head-tail",
    );
    let bottom = 1.4;
    assert!(is_band(at(&image, &camera, [0.0, top - 0.012, spine_z])));
    assert!(is_band(at(&image, &camera, [0.0, bottom + 0.012, spine_z])));
    assert!(is_cover(at(&image, &camera, [0.0, bottom + 0.03, spine_z])));
    assert!(is_cover(at(&image, &camera, [0.0, 1.5, spine_z])));
}

#[test]
fn the_page_block_is_lighter_than_the_spine() {
    let camera = Camera {
        position: [0.0, 1.85, -0.1],
        pitch: -0.9,
        ..Camera::default()
    };
    for hardcover in [false, true] {
        let style = SpineStyle {
            hardcover,
            material: if hardcover {
                CoverMaterial::Cloth
            } else {
                CoverMaterial::Paper
            },
            ..SpineStyle::default()
        };
        let image = render(
            &lit(vec![book(style, Marker::None)]),
            camera,
            &format!("pages-hard-{hardcover}"),
        );
        let pages = luminance(at(&image, &camera, [0.0, 1.6, -0.48]));
        // Beside the print of the title, which a far spine shows as a strip of ink.
        let spine = luminance(at(&image, &camera, [0.011, 1.55, -0.4]));
        assert!(
            pages > spine + 40.0,
            "hardcover {hardcover}: pages {pages}, spine {spine}"
        );
    }
}

fn differing(a: &Image, b: &Image, x0: f32, y0: f32, x1: f32, y1: f32) -> Vec<(u32, u32)> {
    let mut out = Vec::new();
    for y in y0.max(0.0) as u32..(y1.min(a.height as f32 - 1.0) as u32) {
        for x in x0.max(0.0) as u32..(x1.min(a.width as f32 - 1.0) as u32) {
            let (p, q) = (a.pixel(x, y), b.pixel(x, y));
            if (0..3).any(|c| (p[c] as i32 - q[c] as i32).abs() > 40) {
                out.push((x, y));
            }
        }
    }
    out
}

#[test]
fn a_slip_shows_above_a_to_read_book_and_a_next_up_slip_has_the_accent_colour() {
    let camera = camera();
    let style = SpineStyle {
        seed: 7,
        ..SpineStyle::default()
    };
    let plain = render(&lit(vec![book(style, Marker::None)]), camera, "no-slip");
    let slip = render(
        &lit(vec![book(style, Marker::PaperSlip)]),
        camera,
        "paper-slip",
    );
    let [x0, y1] = camera.project([-0.05, 1.602, -0.4], W, H).unwrap();
    let [x1, y0] = camera.project([0.05, 1.64, -0.4], W, H).unwrap();
    let paper = differing(&plain, &slip, x0, y0, x1, y1);
    // The slip turns only a little: a narrow strip shows from the front.
    assert!(paper.len() > 8, "slip pixels: {}", paper.len());
    for &(x, y) in &paper {
        let p = slip.pixel(x, y);
        assert!(
            p[0] > 40 && (p[0] as i32 - p[2] as i32).abs() < 30,
            "paper at {x},{y}: {p:?}"
        );
    }

    let mut renderer = Renderer::with_default_device(
        &lit(vec![book(style, Marker::AccentSlip)]),
        Settings::default(),
    )
    .unwrap();
    renderer.set_accent([0.05, 0.6, 0.08]);
    let accent = renderer
        .render_image(
            &Frame {
                camera,
                moved_books: &[],
            },
            W,
            H,
        )
        .unwrap();
    save(&accent, "accent-slip");
    let green = differing(&plain, &accent, x0, y0, x1, y1);
    assert!(green.len() > 8, "accent pixels: {}", green.len());
    for &(x, y) in &green {
        let p = accent.pixel(x, y);
        assert!(
            // Green: the tone map keeps the hue of the dark pixels at the edge of the slip.
            p[1] as f32 > 1.6 * p[0].max(p[2]) as f32,
            "accent at {x},{y}: {p:?}"
        );
    }
}

#[test]
fn the_ribbon_length_follows_the_progress() {
    let camera = Camera {
        position: [0.0, 1.35, 0.35],
        ..Camera::default()
    };
    let style = SpineStyle::default();
    let plain = render(&lit(vec![book(style, Marker::None)]), camera, "no-ribbon");
    for progress in [0.0f32, 0.5, 1.0] {
        let marker = Marker::Ribbon {
            progress,
            lead: 0.0,
        };
        let image = render(
            &lit(vec![book(style, marker)]),
            camera,
            &format!("ribbon-{progress}"),
        );
        // The ribbon hangs 6 mm behind the spine, 4.5 mm right of the middle.
        let z = -0.406;
        let [x0, _] = camera.project([-0.002, 1.4, z], W, H).unwrap();
        let [x1, _] = camera.project([0.011, 1.4, z], W, H).unwrap();
        let [_, below_book] = camera.project([0.0, 1.4, z], W, H).unwrap();
        let ribbon = differing(&plain, &image, x0, below_book + 1.0, x1, H as f32);
        let lowest = ribbon.iter().map(|p| p.1).max().expect("a ribbon") as f32;
        let length = Marker::ribbon_length(progress);
        let [_, end] = camera.project([0.0, 1.4 - length, z], W, H).unwrap();
        assert!(
            (lowest - end).abs() <= 3.0,
            "progress {progress}: the ribbon ends at row {lowest}, expected {end}"
        );
    }
}

fn titled_row(count: usize, z: f32) -> (Vec<BookInstance>, Vec<SpineText>) {
    let titles = [
        "Winter Harbour",
        "The Glass Orchard",
        "Salt and Iron",
        "A Map of Rain",
        "North of Silence",
        "The Lantern Keeper",
        "Small Hours",
        "Paper Birds",
    ];
    let books = (0..count)
        .map(|i| BookInstance {
            position: [(i as f32 - (count as f32 - 1.0) / 2.0) * 0.031, 1.5, z],
            size: [0.03, 0.2, 0.15],
            color: [0.7, 0.62, 0.45],
            band_color: [0.02, 0.02, 0.02],
            roughness: 0.8,
            style: SpineStyle {
                ink: Ink::Dark,
                seed: i as u8,
                ..SpineStyle::default()
            }
            .bits(),
            ..BookInstance::default()
        })
        .collect();
    let texts = (0..count)
        .map(|i| SpineText {
            title: titles[i % titles.len()].into(),
            surname: "Lindqvist".into(),
            ..SpineText::default()
        })
        .collect();
    (books, texts)
}

fn ink_pixels(image: &Image, camera: &Camera, x: f32, z: f32) -> usize {
    let [x0, y0] = camera.project([x - 0.012, 1.58, z + 0.075], W, H).unwrap();
    let [x1, y1] = camera.project([x + 0.012, 1.42, z + 0.075], W, H).unwrap();
    let mut n = 0;
    for y in y0 as u32..y1 as u32 {
        for xx in x0 as u32..x1 as u32 {
            let p = image.pixel(xx, y);
            if luminance([p[0], p[1], p[2]]) < 160.0 {
                n += 1;
            }
        }
    }
    n
}

#[test]
fn an_atlas_slot_shows_the_title_and_far_books_have_none() {
    let camera = camera();
    let (books, texts) = titled_row(3, -0.475);
    let scene = lit(books);
    let mut renderer = Renderer::with_default_device(&scene, Settings::default()).unwrap();
    let frame = Frame {
        camera,
        moved_books: &[],
    };
    let before = renderer.render_image(&frame, W, H).unwrap();
    renderer
        .set_spine_texts(texts.clone(), fonts(), SpineAtlasConfig::default())
        .unwrap();
    let after = renderer.render_image_settled(&frame, W, H).unwrap();
    save(&after, "titles");
    assert_eq!(renderer.spine_status().shown, 3);
    let (blank, titled) = (
        ink_pixels(&before, &camera, 0.0, -0.475),
        ink_pixels(&after, &camera, 0.0, -0.475),
    );
    assert!(blank < 5, "no title yet: {blank} dark pixels");
    assert!(titled > 100, "the title: {titled} dark pixels");

    // The same books 9 m away: farther than `max_distance`.
    let (books, _) = titled_row(3, -9.0);
    let mut renderer = Renderer::with_default_device(&lit(books), Settings::default()).unwrap();
    renderer
        .set_spine_texts(texts, fonts(), SpineAtlasConfig::default())
        .unwrap();
    renderer.render_image_settled(&frame, W, H).unwrap();
    let status = renderer.spine_status();
    assert_eq!((status.wanted, status.shown), (0, 0));
}

#[test]
fn spine_drawing_never_runs_on_the_calling_thread() {
    let camera = camera();
    let (books, texts) = titled_row(8, -0.475);
    let mut renderer = Renderer::with_default_device(&lit(books), Settings::default()).unwrap();
    renderer
        .set_spine_texts(texts, fonts(), SpineAtlasConfig::default())
        .unwrap();
    renderer
        .render_image_settled(
            &Frame {
                camera,
                moved_books: &[],
            },
            W,
            H,
        )
        .unwrap();
    let s = renderer.spine_status();
    println!(
        "{} spines: drawing {:.3} ms each on the worker; uploads {:.4} ms each on the calling thread",
        s.drawn,
        s.draw_ms / s.drawn as f64,
        s.upload_ms / s.uploaded as f64
    );
    assert_eq!(s.drawn, 8);
    assert_eq!(s.drawn_on_render_thread, 0);
}

#[cfg(target_os = "macos")]
fn read(buffer: &core_video::pixel_buffer::CVPixelBuffer) -> Image {
    use core_video::pixel_buffer::kCVPixelBufferLock_ReadOnly;
    assert_eq!(buffer.lock_base_address(kCVPixelBufferLock_ReadOnly), 0);
    let (w, h, stride) = (
        buffer.get_width(),
        buffer.get_height(),
        buffer.get_bytes_per_row(),
    );
    let base = unsafe { buffer.get_base_address() } as *const u8;
    let mut rgba = Vec::new();
    for y in 0..h {
        let row = unsafe { std::slice::from_raw_parts(base.add(y * stride), w * 4) };
        for p in row.chunks_exact(4) {
            rgba.extend_from_slice(&[p[2], p[1], p[0], p[3]]);
        }
    }
    buffer.unlock_base_address(kCVPixelBufferLock_ReadOnly);
    Image {
        width: w as u32,
        height: h as u32,
        rgba,
    }
}

/// Metal only: the frame waits on the GPU for a shared event. On Linux the atlas writes go
/// through the queue before the next submission (docs/engine/render3d.md, "Linux").
#[cfg(target_os = "macos")]
#[test]
fn a_new_slot_does_not_change_a_frame_that_the_gpu_has_not_drawn() {
    // Two groups of 4 books, left and right; an atlas of 4 slots holds one group.
    let (mut books, mut texts) = titled_row(4, -0.475);
    for b in &mut books {
        b.position[0] -= 0.4;
    }
    let (right, right_texts) = titled_row(4, -0.475);
    for mut b in right {
        b.position[0] += 0.4;
        books.push(b);
    }
    for (i, mut t) in right_texts.into_iter().enumerate() {
        t.title = format!("Other Book {i}");
        texts.push(t);
    }
    let config = SpineAtlasConfig {
        slots: 4,
        ..SpineAtlasConfig::default()
    };
    let left = Camera {
        yaw: 0.6,
        ..camera()
    };
    let right = Camera {
        yaw: -0.6,
        ..camera()
    };
    let mut renderer = Renderer::with_default_device(&lit(books), Settings::default()).unwrap();
    renderer.set_spine_texts(texts, fonts(), config).unwrap();
    let frame = |camera| Frame {
        camera,
        moved_books: &[],
    };
    let reference = renderer.render_image_settled(&frame(left), W, H).unwrap();
    save(&reference, "reassign-reference");
    let shown_left = renderer.spine_status().shown;
    assert!(shown_left >= 3, "{shown_left} titles");

    let queue = renderer.device().new_command_queue();
    let event = renderer.device().new_shared_event();
    let held = queue.new_command_buffer().to_owned();
    held.encode_wait_for_event(&event, 1);
    let mut ring = ryn_render3d::PixelBufferRing::new(W, H).unwrap();
    let held_target = ryn_render3d::new_pixel_buffer(W, H).unwrap();
    renderer
        .encode_frame(&held, &held_target, &frame(left))
        .unwrap();
    held.commit();
    let uploaded_before = renderer.spine_status().uploaded;
    let mut later = Vec::new();
    let start = std::time::Instant::now();
    while renderer.spine_status().uploaded < uploaded_before + 3 {
        assert!(
            start.elapsed().as_secs() < 20,
            "the right titles never came"
        );
        let cb = queue.new_command_buffer().to_owned();
        renderer
            .encode_frame(&cb, ring.next_buffer(), &frame(right))
            .unwrap();
        cb.commit();
        later.push(cb);
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    event.set_signaled_value(1);
    for cb in &later {
        cb.wait_until_completed();
    }
    held.wait_until_completed();
    let image = read(&held_target);
    save(&image, "reassign-held");
    let diff = (0..H)
        .flat_map(|y| (0..W).map(move |x| (x, y)))
        .filter(|&(x, y)| {
            let (a, b) = (image.pixel(x, y), reference.pixel(x, y));
            (0..3).any(|c| (a[c] as i32 - b[c] as i32).abs() > 3)
        })
        .count();
    assert_eq!(
        diff, 0,
        "{diff} pixels differ from the frame before the reassignment"
    );
}

#[test]
fn the_moved_book_shows_its_cover() {
    let (books, texts) = titled_row(1, -2.0);
    let camera = camera();
    let mut instance = books[0];
    instance.position = [0.0, 1.5, -0.5];
    instance.rotation = quat_from_yaw(-FRAC_PI_2);
    let moved = [MovedBook::new(0, instance)];
    let frame = Frame {
        camera,
        moved_books: &moved,
    };
    let (cw, ch) = (64u32, 96u32);
    let mut rgba = Vec::new();
    for _y in 0..ch {
        for x in 0..cw {
            rgba.extend_from_slice(if x < cw / 2 {
                &[220, 30, 30, 255]
            } else {
                &[30, 30, 220, 255]
            });
        }
    }
    let mut renderer = Renderer::with_default_device(&lit(books), Settings::default()).unwrap();
    renderer
        .set_spine_texts(texts, fonts(), SpineAtlasConfig::default())
        .unwrap();
    renderer.set_cover(
        0,
        Some(Texture {
            compressed: None,
            width: cw,
            height: ch,
            rgba,
            color_space: ryn_render3d::ColorSpace::Srgb,
        }),
    );
    let image = renderer.render_image_settled(&frame, W, H).unwrap();
    save(&image, "cover-image");
    let spine_half = at(&image, &camera, [-0.035, 1.5, -0.485]);
    let fore_half = at(&image, &camera, [0.035, 1.5, -0.485]);
    assert!(
        spine_half[0] > spine_half[2] + 60,
        "spine half: {spine_half:?}"
    );
    assert!(
        fore_half[2] > fore_half[0] + 60,
        "fore-edge half: {fore_half:?}"
    );

    renderer.set_cover(0, None);
    let image = renderer.render_image_settled(&frame, W, H).unwrap();
    save(&image, "cover-plain");
    let [x0, y0] = camera.project([-0.06, 1.58, -0.485], W, H).unwrap();
    let [x1, y1] = camera.project([0.06, 1.42, -0.485], W, H).unwrap();
    let (mut ink, mut cover) = (0, 0);
    for y in y0 as u32..y1 as u32 {
        for x in x0 as u32..x1 as u32 {
            let p = image.pixel(x, y);
            if luminance([p[0], p[1], p[2]]) < 160.0 {
                ink += 1;
            } else if p[0] > 170 {
                cover += 1;
            }
        }
    }
    assert!(ink > 80 && cover > ink, "ink {ink}, cover {cover}");
}

#[test]
fn a_shelf_scene_renders_markers_titles_and_moved_books_together() {
    let mut books = Vec::new();
    let mut texts = Vec::new();
    for i in 0..120u32 {
        let style = SpineStyle {
            bands: [
                Bands::None,
                Bands::Lines,
                Bands::Head,
                Bands::HeadTail,
                Bands::Raised,
                Bands::Tail,
            ][i as usize % 6],
            material: [
                CoverMaterial::Paper,
                CoverMaterial::Cloth,
                CoverMaterial::Leather,
            ][i as usize % 3],
            hardcover: i % 2 == 0,
            jacket: i % 5 == 0,
            wear: (i % 16) as u8,
            seed: i as u8,
            ..SpineStyle::default()
        };
        let marker = [
            Marker::None,
            Marker::PaperSlip,
            Marker::AccentSlip,
            Marker::Ribbon {
                progress: 0.3,
                lead: 0.015,
            },
        ][i as usize % 4];
        books.push(BookInstance {
            position: [-1.8 + 0.03 * i as f32, 1.5, -1.0],
            size: [0.028, 0.2, 0.15],
            style: style.bits(),
            flags: marker.bits(),
            ..BookInstance::default()
        });
        texts.push(SpineText {
            title: format!("Book {i}"),
            surname: "Author".into(),
            ..SpineText::default()
        });
    }
    let mut scene = lit(books);
    scene.materials.push(Material::default());
    scene
        .meshes
        .push(Mesh::cuboid([0.0, 1.39, -1.0], [4.0, 0.02, 0.3], 0));
    let mut renderer = Renderer::with_default_device(&scene, Settings::default()).unwrap();
    renderer
        .set_spine_texts(texts, fonts(), SpineAtlasConfig::default())
        .unwrap();
    let mut moved = scene.books[3];
    moved.position[2] += 0.3;
    let image = renderer
        .render_image_settled(
            &Frame {
                camera: camera(),
                moved_books: &[MovedBook::new(3, moved)],
            },
            W,
            H,
        )
        .unwrap();
    save(&image, "shelf");
    assert!(renderer.spine_status().shown > 20);
}

#[test]
fn a_slip_never_comes_out_through_a_cover_of_a_thin_book() {
    let camera = Camera {
        position: [0.4, 1.55, -0.45],
        yaw: FRAC_PI_2,
        ..Camera::default()
    };
    let thin = |seed: u8, marker: Marker| BookInstance {
        size: [0.012, 0.2, 0.15],
        ..book(
            SpineStyle {
                seed,
                ..SpineStyle::default()
            },
            marker,
        )
    };
    let [x0, y0] = camera.project([0.006, 1.595, -0.4], W, H).unwrap();
    let [x1, y1] = camera.project([0.006, 1.45, -0.475], W, H).unwrap();
    for seed in [3u8, 17, 40, 77, 101, 150, 199, 250] {
        let plain = render(&lit(vec![thin(seed, Marker::None)]), camera, "thin");
        let slip = render(
            &lit(vec![thin(seed, Marker::PaperSlip)]),
            camera,
            "thin-slip",
        );
        let out = differing(&plain, &slip, x0.min(x1), y0, x0.max(x1), y1);
        assert!(
            out.is_empty(),
            "seed {seed}: {} pixels of the slip on the cover",
            out.len()
        );
    }
}

#[test]
fn a_white_spine_in_the_sun_does_not_burn_out() {
    // A white jacket in full sun, exposed for a dim room: a photograph keeps the texture of
    // the paper; a burnt-out spine read as a white blotch.
    let mut white = book(
        SpineStyle {
            hardcover: true,
            jacket: true,
            ..SpineStyle::default()
        },
        Marker::None,
    );
    white.color = [0.85, 0.83, 0.78];
    white.roughness = 0.45;
    let mut scene = lit(vec![white]);
    if let Some(sun) = scene.sun.as_mut() {
        sun.intensity = 12.0;
    }
    let camera = camera();
    let mut renderer = Renderer::with_default_device(
        &scene,
        Settings {
            exposure: 3.0,
            tone_map: ryn_render3d::ToneMap::Agx,
            ..Settings::default()
        },
    )
    .unwrap();
    let image = renderer
        .render_image(
            &Frame {
                camera,
                moved_books: &[],
            },
            W,
            H,
        )
        .unwrap();
    save(&image, "white-sun");
    let [x, y] = camera.project([0.0, 1.5, -0.4], W, H).unwrap();
    let mut brightest = 0u8;
    for dy in -40..40i32 {
        for dx in -6..6i32 {
            let p = image.pixel((x as i32 + dx) as u32, (y as i32 + dy) as u32);
            brightest = brightest.max(p[0]).max(p[1]).max(p[2]);
        }
    }
    assert!(brightest < 248, "{brightest}");
}

#[test]
fn a_slip_stays_under_the_shelf_above_its_book() {
    // A shelf 10 mm above the head: the slip sticks out at most 6 mm.
    let camera = camera();
    let style = SpineStyle {
        seed: 7,
        ..SpineStyle::default()
    };
    let plain = render(&lit(vec![book(style, Marker::None)]), camera, "no-slip");
    let mut slipped = book(style, Marker::PaperSlip);
    slipped.flags = Marker::PaperSlip.bits_with_room(0.010);
    assert_eq!(Marker::slip_room(slipped.flags), Some(0.010));
    let slip = render(&lit(vec![slipped]), camera, "slip-room");
    let top = 1.6;
    let [x0, y0] = camera.project([-0.05, top + 0.032, -0.4], W, H).unwrap();
    let [x1, y1] = camera.project([0.05, top + 0.007, -0.4], W, H).unwrap();
    let above = differing(&plain, &slip, x0, y0, x1, y1);
    assert!(
        above.is_empty(),
        "{} pixels of the slip above the room",
        above.len()
    );
    // Without the room it sticks out 2 to 2.8 cm.
    let free = render(
        &lit(vec![book(style, Marker::PaperSlip)]),
        camera,
        "slip-free",
    );
    assert!(!differing(&plain, &free, x0, y0, x1, y1).is_empty());
}

#[test]
fn near_books_draw_the_mesh_and_far_books_the_box() {
    let row = |z: f32| -> Vec<BookInstance> {
        (0..64)
            .map(|i| BookInstance {
                position: [-0.6 + i as f32 * 0.02, 1.5, z],
                size: [0.018, 0.2, 0.14],
                ..BookInstance::default()
            })
            .collect()
    };
    let mut books = row(-0.5);
    books.extend(row(-8.0));
    let mut renderer = Renderer::with_default_device(&lit(books), Settings::default()).unwrap();
    renderer
        .render_image(
            &Frame {
                camera: camera(),
                moved_books: &[],
            },
            W,
            H,
        )
        .unwrap();
    let stats = renderer.last_stats();
    assert_eq!(stats.drawn_books, 128);
    assert_eq!(stats.mesh_books, 64);
}

fn last_book_row(image: &Image, camera: &Camera, from: [f32; 3]) -> u32 {
    let [x, y] = camera.project(from, image.width, image.height).unwrap();
    let mut row = y as u32;
    while row + 1 < image.height && luminance(rgb(image, x, (row + 1) as f32)) < 200.0 {
        row += 1;
    }
    row
}

#[test]
fn a_hardcover_spine_is_round_in_its_outline() {
    // From straight above the head: the spine is at the bottom of the image. A round
    // spine stands out further in the middle than near the covers; a flat face of a box
    // gives a straight outline that only a shaded normal could make look round.
    let camera = Camera {
        position: [0.0, 1.85, -0.43],
        pitch: -1.56,
        ..Camera::default()
    };
    let mut book = book(
        SpineStyle {
            hardcover: true,
            material: CoverMaterial::Cloth,
            ..SpineStyle::default()
        },
        Marker::None,
    );
    book.size = [0.04, 0.2, 0.15];
    book.color = [0.3, 0.05, 0.05];
    let scene = Scene {
        background: [1.0; 3],
        ..lit(vec![book])
    };
    let image = render(&scene, camera, "round-spine");
    let middle = last_book_row(&image, &camera, [0.0, 1.6, -0.406]);
    let side = last_book_row(&image, &camera, [0.017, 1.6, -0.406]);
    assert!(middle >= side + 2, "middle {middle}, side {side}");
}
