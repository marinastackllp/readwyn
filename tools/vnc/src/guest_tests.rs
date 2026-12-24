use super::*;

#[test]
fn the_last_line_with_the_prefix_gives_the_numbers() {
    let log = "DISPLAY 1600 1200\nCONTENT 1 2 3 4\nnoise\nCONTENT 10 20.5 300 400\n";
    assert_eq!(
        last_numbers(log, "CONTENT "),
        Some(vec![10.0, 20.5, 300.0, 400.0])
    );
    assert_eq!(last_numbers(log, "DISPLAY "), Some(vec![1600.0, 1200.0]));
    assert_eq!(last_numbers(log, "POPOVER "), None);
}

#[test]
fn a_retina_capture_is_cropped_at_twice_the_points_and_scaled_down() {
    let screen = RgbImage::from_fn(8, 6, |x, y| {
        if (2..6).contains(&x) && (2..4).contains(&y) {
            image::Rgb([200, 100, 50])
        } else {
            image::Rgb([0, 0, 0])
        }
    });
    let part = crop(&screen, 4.0, (1.0, 1.0, 2.0, 1.0));
    assert_eq!(part.dimensions(), (2, 1));
    assert!(part.pixels().all(|p| p.0 == [200, 100, 50]));
}

#[test]
fn a_capture_at_the_size_of_the_points_is_cropped_without_scaling() {
    let screen = RgbImage::from_fn(5, 4, |x, y| image::Rgb([x as u8, y as u8, 7]));
    let part = crop(&screen, 5.0, (1.0, 2.0, 3.0, 2.0));
    assert_eq!(part.dimensions(), (3, 2));
    assert_eq!(part.get_pixel(0, 0).0, [1, 2, 7]);
    assert_eq!(part.get_pixel(2, 1).0, [3, 3, 7]);
}

#[test]
fn a_window_that_reaches_past_the_screen_keeps_the_scale_of_its_visible_part() {
    let screen = RgbImage::from_fn(4, 2, |x, y| image::Rgb([50 * x as u8, 100 * y as u8, 7]));
    let right = crop(&screen, 4.0, (2.0, 0.0, 4.0, 2.0));
    assert_eq!(right.dimensions(), (2, 2));
    assert_eq!(right.get_pixel(0, 0).0, [100, 0, 7]);
    assert_eq!(right.get_pixel(1, 1).0, [150, 100, 7]);
    let left = crop(&screen, 4.0, (-1.0, -1.0, 3.0, 2.0));
    assert_eq!(left.dimensions(), (2, 1));
    assert_eq!(left.get_pixel(0, 0).0, [0, 0, 7]);
    assert_eq!(left.get_pixel(1, 0).0, [50, 0, 7]);

    let retina = RgbImage::from_fn(8, 4, |x, _| image::Rgb([50 * (x / 2) as u8, 0, 7]));
    let bottom = crop(&retina, 4.0, (0.0, 1.0, 4.0, 3.0));
    assert_eq!(bottom.dimensions(), (4, 1));
}

#[test]
fn without_a_prefix_a_command_runs_through_tart_exec() {
    assert_eq!(
        guest_command("vm", None, "true"),
        ["tart", "exec", "vm", "bash", "-lc", "true"]
    );
}

#[test]
fn a_prefix_takes_the_place_of_tart_exec() {
    let prefix = "incus exec box:vm --user 1000 --";
    assert_eq!(
        guest_command("vm", Some(prefix), "id -u"),
        [
            "incus", "exec", "box:vm", "--user", "1000", "--", "bash", "-lc", "id -u"
        ]
    );
    assert_eq!(
        guest_command("vm", Some("  "), "true"),
        ["tart", "exec", "vm", "bash", "-lc", "true"]
    );
}
