use super::*;

fn solid(r: u8, g: u8, b: u8) -> RgbaImage {
    RgbaImage::from_pixel(60, 90, image::Rgba([r, g, b, 255]))
}

fn look() -> StackLook {
    StackLook {
        blank: 0xeceef2ff,
        shadows: vec![
            StackShadow {
                y: 1.0,
                blur: 2.0,
                spread: 0.0,
                color: 0x0d10171a,
            },
            StackShadow {
                y: 8.0,
                blur: 20.0,
                spread: -8.0,
                color: 0x0d10174d,
            },
        ],
    }
}

/// The color at the point `(x, y)` of the place of the stack, in pixels of the window.
fn at(picture: &RgbaImage, scale: f32, x: f32, y: f32) -> [u8; 4] {
    let px = ((x + PAD) * scale) as u32;
    let py = ((y + PAD) * scale) as u32;
    picture.get_pixel(px, py).0
}

/// The shadow of a cover in front darkens the covers behind it a little, as in a browser.
fn near(a: [u8; 4], b: [u8; 4]) -> bool {
    a.iter().zip(b).all(|(x, y)| x.abs_diff(y) <= 6)
}

/// 3 covers, the book finished last given last: it stands in front, and the covers behind
/// show at the left (`docs/reading/stats.md`, "The years").
#[test]
fn the_cover_given_last_stands_in_front() {
    let (back, middle, front) = (solid(200, 0, 0), solid(0, 200, 0), solid(0, 0, 200));
    let picture = paint(&[Some(&back), Some(&middle), Some(&front)], &look(), 2.0);
    assert_eq!(picture.dimensions(), (144, 144));
    // The middle of the front cover: 16 + 12 = 28 px from the left, 23 px from the top.
    let seen = at(&picture, 2.0, 28.0, 23.0);
    assert!(near(seen, [0, 0, 200, 255]), "{seen:?} at (28.0, 23.0)");
    // Left of the front cover, the middle cover shows; left of that, the back cover.
    let seen = at(&picture, 2.0, 13.0, 23.0);
    assert!(near(seen, [0, 200, 0, 255]), "{seen:?} at (13.0, 23.0)");
    let seen = at(&picture, 2.0, 3.0, 23.0);
    assert!(near(seen, [200, 0, 0, 255]), "{seen:?} at (3.0, 23.0)");
    // Above the covers, outside every shadow, the picture is clear.
    assert_eq!(at(&picture, 2.0, 20.0, -12.0)[3], 0);
}

#[test]
fn one_cover_stands_upright_in_the_middle_and_a_missing_cover_is_blank() {
    let picture = paint(&[None], &look(), 1.0);
    assert_eq!(picture.dimensions(), (72, 72));
    let seen = at(&picture, 1.0, 20.0, 23.0);
    assert!(
        near(seen, [0xec, 0xee, 0xf2, 255]),
        "{seen:?} at (20.0, 23.0)"
    );
    // Upright: the cover ends 12 px each side of the middle, at the top too.
    let seen = at(&picture, 1.0, 10.0, 9.0);
    assert!(
        near(seen, [0xec, 0xee, 0xf2, 255]),
        "{seen:?} at (10.0, 9.0)"
    );
    assert!(at(&picture, 1.0, 6.0, 4.0)[3] <= 1, "outside the cover");
}

#[test]
fn a_cover_shadow_falls_below_the_cover() {
    let picture = paint(&[None], &look(), 1.0);
    let below = at(&picture, 1.0, 20.0, 44.0);
    assert!(below[3] > 0, "{below:?}");
    assert!(below[3] < 0x4d, "{below:?}");
}

#[test]
fn the_places_of_the_covers() {
    assert!(slots(0).is_empty());
    assert_eq!(slots(1)[0].degrees, 0.0);
    let three = slots(3);
    assert_eq!(
        three
            .iter()
            .map(|s| (s.left, s.degrees))
            .collect::<Vec<_>>(),
        vec![(0.0, -10.0), (8.0, 0.0), (16.0, 9.0)]
    );
    assert_eq!(slots(5).len(), 3);
}
