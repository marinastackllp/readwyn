use super::*;
use ryn_api::LinkTarget;

const AREA: (f32, f32) = (1280.0, 748.0);

fn placed(natural: (u32, u32), rect: (f32, f32)) -> PlacedImage {
    PlacedImage {
        path: "plan.png".into(),
        rect: Rect {
            x: 0.0,
            y: 0.0,
            width: rect.0,
            height: rect.1,
        },
        offset: 0,
        alt: Some("Plan of the house".to_owned()),
        link: None,
        in_line: false,
        natural: Some(natural),
    }
}

fn open(size: (u32, u32)) -> OpenPicture {
    let picture = placed(size, (10.0, 10.0)).large().expect("a large picture");
    let mut open = OpenPicture::new(picture);
    open.set_area(AREA);
    open
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.5
}

#[test]
fn only_a_picture_that_the_page_makes_smaller_opens() {
    assert!(placed((1200, 900), (400.0, 300.0)).large().is_some());
    assert!(placed((400, 300), (400.0, 300.0)).large().is_none());
    assert!(placed((420, 315), (400.0, 300.0)).large().is_none());
    assert!(placed((0, 300), (400.0, 300.0)).large().is_none());
    let unknown = PlacedImage {
        natural: None,
        ..placed((1200, 900), (400.0, 300.0))
    };
    assert!(unknown.large().is_none());
}

#[test]
fn a_link_a_sign_in_a_line_and_an_ornament_do_not_open() {
    let plate = || placed((1200, 900), (400.0, 300.0));
    let link = PlacedImage {
        link: Some(LinkTarget::default().into()),
        ..plate()
    };
    assert!(link.large().is_none());
    let sign = PlacedImage {
        in_line: true,
        ..plate()
    };
    assert!(sign.large().is_none());
    let bare = |rect: (f32, f32)| PlacedImage {
        alt: Some(String::new()),
        ..placed((1200, 900), rect)
    };
    assert!(bare((120.0, 90.0)).large().is_none());
    assert!(bare((120.0, 90.0)).is_decoration());
    let map = bare((400.0, 300.0));
    assert_eq!(map.large().expect("a map").alt, None);
    assert!(!map.is_decoration(), "a picture that opens has a node");
}

#[test]
fn a_picture_fits_in_the_window_in_the_middle() {
    for size in [(1200, 900), (4000, 300), (300, 4000)] {
        let rect = open(size).rect();
        assert!(
            near(rect.width * size.1 as f32 / size.0 as f32, rect.height),
            "its own shape: {rect:?}"
        );
        assert!(near(rect.x, AREA.0 - rect.x - rect.width), "{rect:?}");
        assert!(near(rect.y, AREA.1 - rect.y - rect.height), "{rect:?}");
        assert!(rect.x >= INSET_X - 0.1 && rect.y >= INSET_Y - 0.1);
        assert!(near(rect.x, INSET_X) || near(rect.y, INSET_Y), "{rect:?}");
    }
}

#[test]
fn a_small_picture_does_not_grow_over_the_double_of_its_size() {
    let rect = open((40, 30)).rect();
    assert_eq!((rect.width, rect.height), (80.0, 60.0));
    assert_eq!((rect.x, rect.y), (600.0, 344.0));
}

#[test]
fn a_click_zooms_around_its_point_and_a_second_click_fits_again() {
    let mut picture = open((2400, 1800));
    let fitted = picture.rect();
    let at = (
        fitted.x + fitted.width * 0.6,
        fitted.y + fitted.height * 0.4,
    );
    assert!(picture.click(at));
    let large = picture.rect();
    assert!(near(large.width, 2400.0), "its own size: {large:?}");
    assert!(near(large.x + large.width * 0.6, at.0), "{large:?}");
    assert!(near(large.y + large.height * 0.4, at.1), "{large:?}");
    assert!(picture.click(at));
    assert_eq!(picture.rect(), fitted);
    assert!(!picture.click((2.0, 2.0)), "beside the picture");
    assert!(!picture.is_zoomed());
}

#[test]
fn the_steps_of_the_zoom_end_at_the_fit_and_at_its_largest_size() {
    let mut picture = open((1200, 900));
    picture.step(false);
    assert!(!picture.is_zoomed());
    picture.step(true);
    assert_eq!(picture.zoom, ZOOM_STEP);
    for _ in 0..20 {
        picture.step(true);
    }
    assert_eq!(picture.zoom, MAX_ZOOM);
    picture.fit();
    assert!(!picture.is_zoomed());
    picture.wheel_zoom(SWIPE_DISTANCE, (600.0, 300.0));
    assert!((picture.zoom - ZOOM_STEP).abs() < 1e-4, "{}", picture.zoom);
}

#[test]
fn a_zoomed_picture_moves_to_its_edges_and_no_further() {
    let mut picture = open((1200, 900));
    let fitted = picture.rect();
    picture.pan(50.0, 50.0);
    assert_eq!(picture.rect(), fitted, "a fitted picture does not move");
    assert!(picture.click((640.0, 374.0)));
    picture.pan(1e6, 1e6);
    let start = picture.rect();
    assert!(
        near(start.x, INSET_X) && near(start.y, INSET_Y),
        "{start:?}"
    );
    picture.pan(-1e6, -1e6);
    let end = picture.rect();
    assert!(near(end.x + end.width, AREA.0 - INSET_X), "{end:?}");
    assert!(near(end.y + end.height, AREA.1 - INSET_Y), "{end:?}");
    picture.set_area((600.0, 500.0));
    let small = picture.rect();
    assert!(small.x <= INSET_X && small.x + small.width >= 600.0 - INSET_X);
}
