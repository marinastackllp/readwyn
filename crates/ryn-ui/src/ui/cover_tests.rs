use super::*;
use gpui::AbsoluteLength;

fn length(value: f32) -> Option<AbsoluteLength> {
    Some(px(value).into())
}

#[test]
fn a_cover_and_a_thumbnail_have_round_corners_and_the_shadow_of_a_cover() {
    let t = Theme::default_theme();
    for (thumb, radius) in [(false, 4.), (true, 2.)] {
        let mut cover = cover(t, None, 40., thumb);
        let style = cover.style();
        assert_eq!(style.corner_radii.top_left, length(radius), "{thumb}");
        assert_eq!(style.corner_radii.bottom_right, length(radius), "{thumb}");
        assert_eq!(style.box_shadow, Some(shadows(t.cover_shadow)), "{thumb}");
    }
}

#[test]
fn the_picture_of_a_cover_has_the_round_corners_of_its_box() {
    let source = gpui::ImageSource::from(PathBuf::from("cover.jpg"));
    let mut picture = box_image(source, 40., 60., 4.);
    let style = picture.style();
    assert_eq!(style.corner_radii.top_left, length(4.));
    assert_eq!(style.corner_radii.bottom_right, length(4.));
}

#[test]
fn only_a_small_cover_is_scaled_to_its_box() {
    let t = Theme::default_theme();
    let scaled = |width| Cover::new(t, None, width, false).scaled;
    assert!(scaled(24.) && scaled(76.));
    assert!(!scaled(150.) && !scaled(220.));
}

#[test]
fn a_tile_that_is_away_lies_under_the_ground_of_the_page() {
    let t = Theme::default_theme();
    let mut wash = away_wash(t);
    let style = wash.style();
    assert_eq!(style.background, Some(c(t.colors.win).opacity(0.6).into()));
    assert_eq!(style.opacity, None);
}
