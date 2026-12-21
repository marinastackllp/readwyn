use super::*;

#[test]
fn the_scales_convert_and_a_part_of_a_star_rounds_up() {
    assert_eq!(from_half_stars(7), 14);
    assert_eq!(from_whole_stars(4), 16);
    assert_eq!(half_stars_up(13), 7);
    assert_eq!(half_stars_up(14), 7);
    assert_eq!(half_stars_up(15), 8);
    assert_eq!(half_stars_up(1), 1);
    assert_eq!(whole_stars_up(13), 4);
    assert_eq!(whole_stars_up(16), 4);
    assert_eq!(whole_stars_up(1), 1);
    assert!(is_valid(1) && is_valid(20));
    assert!(!is_valid(0) && !is_valid(21));
}

#[test]
fn a_number_of_stars_is_a_whole_number_of_quarters() {
    assert_eq!(from_stars(3.75), Some(15));
    assert_eq!(from_stars(0.25), Some(1));
    assert_eq!(from_stars(5.0), Some(20));
    assert_eq!(from_stars(4.0), Some(16));
    assert_eq!(from_stars(3.3), None);
    assert_eq!(from_stars(0.0), None);
    assert_eq!(from_stars(5.25), None);
    assert_eq!(from_stars(f64::NAN), None);
    assert_eq!(stars_number(16), "4");
    assert_eq!(stars_number(14), "3.5");
    assert_eq!(stars_number(15), "3.75");
    assert_eq!(stars_number(1), "0.25");
    for quarters in 1..=MAX {
        let back: f64 = stars_number(quarters).parse().unwrap();
        assert_eq!(from_stars(back), Some(quarters));
    }
}

#[test]
fn the_text_and_the_fills_of_a_rating() {
    assert_eq!(number_text(15), "3¾");
    assert_eq!(number_text(13), "3¼");
    assert_eq!(number_text(14), "3½");
    assert_eq!(number_text(16), "4");
    assert_eq!(number_text(1), "¼");
    assert_eq!(split(15), (3, Part::ThreeQuarters));
    assert_eq!(fills(Some(15)), [4, 4, 4, 3, 0]);
    assert_eq!(fills(Some(20)), [4; 5]);
    assert_eq!(fills(None), [0; 5]);
    assert_eq!(fills(Some(1)), [1, 0, 0, 0, 0]);
}

#[test]
fn a_click_sets_the_quarter_under_the_pointer() {
    assert_eq!(for_click(4, 0.1), 13);
    assert_eq!(for_click(4, 0.3), 14);
    assert_eq!(for_click(4, 0.6), 15);
    assert_eq!(for_click(4, 0.9), 16);
    assert_eq!(for_click(4, 1.0), 16);
    assert_eq!(for_click(4, -2.0), 13);
    assert_eq!(for_click(1, 0.0), 1);
    assert_eq!(for_click(5, f32::NAN), 20);
}
