//! The book in the hand near a solid (docs/library/3d.md, "Camera and movement", and
//! docs/engine/render3d.md, "Moved books"): the user stands against a bay and takes a book out.
//! The hold pose of the book is inside the bay, and the book must still show in front of
//! it, lit as the light in front of the bay.

use ryn_api::{BookId, Genre, Library3dBook, ReadingStatus};
use ryn_library3d::Tier;
use ryn_library3d::movement::{EYE, Input, Player, Pose, Vec3};
use ryn_render3d::{Camera, Frame, Image, MovedBook, Renderer, Settings};
use ryn_scene3d::{HOLD, Library3d, Light, TAKE_OUT_TIME, hold_pose};

const W: u32 = 480;
const H: u32 = 300;

fn books(n: usize) -> Vec<Library3dBook> {
    (0..n)
        .map(|i| {
            let surname = format!("Author{:03}", (i * 7) % 211);
            Library3dBook {
                language: None,
                spine_ratio: None,
                id: BookId(i as u64 + 1),
                title: format!("Book {i}"),
                authors: vec![format!("Anna {surname}")],
                surname,
                series: None,
                year: Some(1950 + (i % 70) as i32),
                pages: Some(200 + ((i * 37) % 400) as u32),
                genre: [Genre::LiteraryFiction, Genre::History, Genre::Fantasy][i % 3],
                genre_chosen: false,
                has_cover: true,
                cover_color: None,
                readable: true,
                status: Some(ReadingStatus::ToRead),
                percent_read: None,
            }
        })
        .collect()
}

fn save(image: &Image, name: &str) {
    if let Ok(dir) = std::env::var("RYN_RENDER3D_OUT") {
        let _ = std::fs::create_dir_all(&dir);
        image
            .save_png(&std::path::Path::new(&dir).join(format!("{name}.png")))
            .unwrap();
    }
}

fn camera(pose: &Pose) -> Camera {
    Camera {
        position: [pose.eye.x as f32, pose.eye.y as f32, pose.eye.z as f32],
        yaw: pose.yaw as f32,
        pitch: pose.pitch as f32,
        fov_y: 55f32.to_radians(),
        ..Camera::default()
    }
}

fn around(image: &Image, camera: &Camera, p: Vec3) -> [f32; 3] {
    let [x, y] = camera
        .project(
            [p.x as f32, p.y as f32, p.z as f32],
            image.width,
            image.height,
        )
        .expect("in front of the camera");
    let mut sum = [0.0; 3];
    let mut n = 0.0;
    for dy in -6..=6 {
        for dx in -6..=6 {
            let px = image.pixel((x as i32 + dx) as u32, (y as i32 + dy) as u32);
            for c in 0..3 {
                sum[c] += px[c] as f32;
            }
            n += 1.0;
        }
    }
    sum.map(|v| v / n)
}

#[test]
fn a_book_taken_out_close_to_a_bay_shows_in_front_of_it() {
    let library = Library3d::new(books(600), Tier::Home);
    let world = library.world();
    // A book at the height of the eye, and the user against its bay: W into the bay.
    let slot = (0..library.len())
        .step_by(5)
        .find(|&s| {
            let t = library.layout.book_transform(s);
            let at = t.centre + t.normal * 0.6;
            let floor = world.ground(at.x, at.z, t.centre.y - 0.5).unwrap_or(-1.0);
            (1.2..1.6).contains(&(t.centre.y - floor))
                && world.is_free(at.x, at.z, floor)
                && world.ceiling(at.x, at.z, floor).is_none()
        })
        .expect("a book at the height of the eye");
    let t = library.layout.book_transform(slot);
    let at = t.centre + t.normal * 0.6;
    let floor = world.ground(at.x, at.z, t.centre.y - 0.5).unwrap();
    let yaw = t.normal.x.atan2(t.normal.z);
    let mut player = Player::new(world, Vec3::new(at.x, floor, at.z), yaw);
    let walk = Input {
        forward: true,
        ..Input::default()
    };
    for _ in 0..120 {
        player.update(world, &walk, 1.0 / 60.0);
    }
    for _ in 0..60 {
        player.update(world, &Input::default(), 1.0 / 60.0);
    }
    let eye = player.pose().eye;
    assert!((eye.y - floor - EYE).abs() < 1e-6);
    let spine = t.centre + t.normal * (t.size.z / 2.0);
    let pose = Pose::looking_at(eye, Vec3::new(spine.x, eye.y, spine.z));
    let (hold, _) = hold_pose(&pose);
    let face = world
        .segment_hit(eye, hold)
        .expect("the hold pose is behind the front of the bay");
    println!(
        "slot {slot}: the front of the bay {:.3} m from the eye, the book at {HOLD} m",
        face * eye.distance(hold)
    );

    let scene = library.scene(Light::Day);
    let mut renderer =
        Renderer::with_default_device(&scene, Settings::default()).expect("renderer");
    renderer.set_light_bake(ryn_scene3d::light_bake(Light::Day, None));
    renderer.wait_for_light();
    let exposure = ryn_scene3d::exposure(Light::Day, renderer.light_level());
    renderer.set_settings(Settings {
        exposure,
        ..ryn_scene3d::settings(Light::Day)
    });
    let cam = camera(&pose);
    let in_hand = library.moved_book(slot, &pose, TAKE_OUT_TIME);
    assert_eq!(in_hand.hand, 1.0);
    let lit = Vec3::new(
        hold.x + f64::from(in_hand.light_shift[0]),
        hold.y + f64::from(in_hand.light_shift[1]),
        hold.z + f64::from(in_hand.light_shift[2]),
    );
    assert!(world.segment_hit(eye, lit).is_none(), "{lit:?}");
    let mut render = |moved: MovedBook, name: &str| {
        let image = renderer
            .render_image_settled(
                &Frame {
                    camera: cam,
                    moved_books: &[moved],
                },
                W,
                H,
            )
            .expect("render");
        save(&image, name);
        image
    };
    // A plain book colour in the hand: magenta, which no wood and no plaster has.
    let magenta = |mut m: MovedBook| {
        m.instance.color = [0.6, 0.02, 0.6];
        m
    };
    let shows = |c: [f32; 3]| c[0] > 1.6 * c[1] && c[2] > 1.6 * c[1];
    let hidden = around(
        &render(
            magenta(MovedBook::new(slot as u32, in_hand.instance)),
            "hand-near-bay-hidden",
        ),
        &cam,
        hold,
    );
    assert!(
        !shows(hidden),
        "the bay hides the book on the old path: {hidden:?}"
    );
    let front = around(&render(magenta(in_hand), "hand-near-bay"), &cam, hold);
    println!("in the hand: {front:?}; hidden: {hidden:?}");
    assert!(shows(front), "{front:?}");
    let unshifted = around(
        &render(
            magenta(in_hand.in_hand(1.0, [0.0; 3])),
            "hand-near-bay-unshifted",
        ),
        &cam,
        hold,
    );
    println!("the light in the bay: {unshifted:?}");
    assert!(front[0] > 40.0, "{front:?}");
    assert!(front[0] >= unshifted[0] - 1.0, "{front:?} {unshifted:?}");
}
