//! The pages of an open book (docs/engine/render3d.md, "The open book"): the pictures of the
//! pages that the reader shows, printed on the paper of the book, and the page block split
//! at the share that the user has read. Offscreen renders, checked at known pixels.
//!
//! Set `RYN_RENDER3D_OUT` to a folder to keep the images of the tests as PNG files.

use std::f32::consts::{FRAC_PI_2, PI};

use ryn_render3d::{
    BookInstance, Camera, ColorSpace, Frame, Image, MovedBook, OpenPages, Renderer, Scene,
    Settings, SpineStyle, Sun, Texture,
};

/// A hardcover 30 mm thick, 240 mm high, 160 mm deep, lying on its back cover with its
/// head away from the camera (-z) and its spine to the left (-x): its +x (the front cover)
/// up, +y to -z, +z to -x. Its spine is at x 0, its fore-edge at x 0.16.
fn book() -> BookInstance {
    BookInstance {
        position: [0.08, 1.0, -3.0],
        rotation: [-0.5, -0.5, 0.5, 0.5],
        size: [0.03, 0.24, 0.16],
        color: [0.05, 0.3, 0.05],
        style: SpineStyle {
            hardcover: true,
            ..Default::default()
        }
        .bits(),
        ..BookInstance::default()
    }
}

fn scene() -> Scene {
    Scene {
        books: vec![book()],
        sun: Some(Sun {
            direction: [0.2, 1.0, 0.3],
            color: [1.0; 3],
            intensity: 3.0,
            shadow: None,
        }),
        ..Scene::default()
    }
}

fn above() -> Camera {
    Camera {
        position: [0.0, 1.55, -3.0],
        pitch: -(FRAC_PI_2 - 1e-4),
        fov_y: 40f32.to_radians(),
        ..Camera::default()
    }
}

fn spread(left: bool) -> Texture {
    let (w, h) = (512u32, 400u32);
    let mut rgba = vec![255u8; (w * h * 4) as usize];
    for y in 0..h {
        for x in 0..w {
            let page = x * 2 / w;
            let (u, v) = ((x % (w / 2)) as f32 / (w / 2) as f32, y as f32 / h as f32);
            let block = (0.25..0.75).contains(&u) && (0.25..0.75).contains(&v);
            let ink = match (page, block) {
                (0, true) if left => [10, 10, 10],
                (1, true) => [230, 20, 20],
                _ => continue,
            };
            let i = ((y * w + x) * 4) as usize;
            rgba[i..i + 3].copy_from_slice(&ink);
        }
    }
    Texture::rgba(w, h, rgba, ColorSpace::Srgb)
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
    let [x, y] = camera.project(p, image.width, image.height).unwrap();
    let px = image.pixel(x as u32, y as u32);
    [px[0], px[1], px[2]]
}

fn luminance(c: [u8; 3]) -> f32 {
    0.2126 * c[0] as f32 + 0.7152 * c[1] as f32 + 0.0722 * c[2] as f32
}

fn is_red(c: [u8; 3]) -> bool {
    c[0] > 40 && c[0] as u32 > 2 * c[1].max(c[2]) as u32
}

fn is_paper(c: [u8; 3]) -> bool {
    let (hi, lo) = (*c.iter().max().unwrap(), *c.iter().min().unwrap());
    hi > 60 && (hi - lo) < hi / 3
}

fn render(
    renderer: &mut Renderer,
    camera: Camera,
    moved: MovedBook,
    (w, h): (u32, u32),
    name: &str,
) -> Image {
    let image = renderer
        .render_image_settled(
            &Frame {
                camera,
                moved_books: &[moved],
            },
            w,
            h,
        )
        .expect("render");
    save(&image, name);
    image
}

/// The middle of the right page: the page block on the back board, right of the spine.
const RIGHT: [f32; 3] = [0.08, 1.0, -3.0];
/// The middle of the left page: the front board and the leaves read, left of the spine.
const LEFT: [f32; 3] = [-0.072, 1.0, -3.0];

#[test]
fn an_open_book_shows_the_pages_of_the_reader_on_its_two_sides() {
    let scene = scene();
    let mut renderer = Renderer::with_default_device(&scene, Settings::default()).unwrap();
    renderer.set_open_pages(
        0,
        Some(OpenPages {
            image: spread(true),
            left: true,
        }),
    );
    let moved = MovedBook::new(0, book())
        .opened(PI + 0.19, 0.0)
        .at_share(0.5);
    let image = render(&mut renderer, above(), moved, (480, 400), "pages-middle");
    let camera = above();
    let right = at(&image, &camera, RIGHT);
    assert!(is_red(right), "the ink of the right page: {right:?}");
    let left = at(&image, &camera, LEFT);
    assert!(luminance(left) < 25.0, "the ink of the left page: {left:?}");
    for p in [[0.145, 1.0, -3.0], [-0.135, 1.0, -3.0], [0.08, 1.0, -2.9]] {
        let c = at(&image, &camera, p);
        assert!(is_paper(c), "no paper at {p:?}: {c:?}");
    }
}

#[test]
fn a_new_book_opens_on_its_endpaper_and_the_first_page_of_the_reader() {
    let scene = scene();
    let mut renderer = Renderer::with_default_device(&scene, Settings::default()).unwrap();
    // One page in the reader: the left side is the board with its endpaper.
    renderer.set_open_pages(
        0,
        Some(OpenPages {
            image: spread(false),
            left: false,
        }),
    );
    let moved = MovedBook::new(0, book()).opened(PI + 0.19, 0.0);
    let camera = above();
    let image = render(&mut renderer, camera, moved, (480, 400), "pages-new-one");
    let right = at(&image, &camera, RIGHT);
    assert!(is_red(right), "the first page on the right: {right:?}");
    let board = at(&image, &camera, [-0.08, 1.0, -3.0]);
    assert!(luminance(board) > 25.0, "the endpaper: {board:?}");
    // Two pages in the reader: the left page is printed on the leaf over the board.
    renderer.set_open_pages(
        0,
        Some(OpenPages {
            image: spread(true),
            left: true,
        }),
    );
    let image = render(&mut renderer, camera, moved, (480, 400), "pages-new-two");
    let left = at(&image, &camera, [-0.08, 1.0, -3.0]);
    assert!(luminance(left) < 25.0, "the ink of the left page: {left:?}");
    assert!(is_red(at(&image, &camera, RIGHT)));
}

fn top_row(image: &Image, camera: &Camera, p: [f32; 3]) -> u32 {
    let [x, _] = camera.project(p, image.width, image.height).unwrap();
    (0..image.height)
        .find(|&y| {
            let px = image.pixel(x as u32, y);
            px[0] as u32 + px[1] as u32 + px[2] as u32 > 30
        })
        .unwrap_or(image.height)
}

#[test]
fn the_share_read_splits_the_page_block_between_the_two_sides() {
    let scene = scene();
    let mut renderer = Renderer::with_default_device(&scene, Settings::default()).unwrap();
    renderer.set_open_pages(
        0,
        Some(OpenPages {
            image: spread(true),
            left: true,
        }),
    );
    let camera = Camera {
        position: [0.0, 1.02, -2.28],
        pitch: -0.03,
        fov_y: 24f32.to_radians(),
        ..Camera::default()
    };
    let shot = |renderer: &mut Renderer, share: f32| {
        let moved = MovedBook::new(0, book())
            .opened(PI + 0.19, 0.0)
            .at_share(share);
        render(
            renderer,
            camera,
            moved,
            (480, 400),
            &format!("pages-tail-{share}"),
        )
    };
    let early = shot(&mut renderer, 0.2);
    let late = shot(&mut renderer, 0.8);
    // Image rows grow downward: a higher top has a smaller row.
    let (right_early, right_late) = (
        top_row(&early, &camera, [0.06, 1.0, -2.88]),
        top_row(&late, &camera, [0.06, 1.0, -2.88]),
    );
    assert!(
        right_early + 8 < right_late,
        "the pages to read stand higher early in the book: rows {right_early} and {right_late}"
    );
    let (left_early, left_late) = (
        top_row(&early, &camera, [-0.12, 1.0, -2.88]),
        top_row(&late, &camera, [-0.12, 1.0, -2.88]),
    );
    assert!(
        left_late + 8 < left_early,
        "the pages read stand higher late in the book, away from the gutter: rows {left_early} and {left_late}"
    );
    assert!(left_late < right_late, "rows {left_late} and {right_late}");
}

#[test]
fn the_pages_go_when_the_book_is_back_on_its_shelf() {
    let scene = scene();
    let mut renderer = Renderer::with_default_device(&scene, Settings::default()).unwrap();
    renderer.set_open_pages(
        0,
        Some(OpenPages {
            image: spread(true),
            left: true,
        }),
    );
    let moved = MovedBook::new(0, book())
        .opened(PI + 0.19, 0.0)
        .at_share(0.5);
    render(&mut renderer, above(), moved, (64, 64), "pages-memory");
    assert!(renderer.has_open_pages(0), "the pages of the open book");
    // The book stands on its shelf: no frame moves it.
    renderer
        .render_image(
            &Frame {
                camera: above(),
                moved_books: &[],
            },
            64,
            64,
        )
        .unwrap();
    assert!(
        !renderer.has_open_pages(0),
        "the pages stay after the book went back"
    );
}
