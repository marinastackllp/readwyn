use super::*;

#[test]
fn every_icon_loads() {
    for icon in Icon::ALL {
        let bytes = Assets.load(icon.path()).unwrap().unwrap();
        assert!(bytes.starts_with(b"<svg"), "{icon:?}");
    }
    assert!(Assets.load("icons/none.svg").unwrap().is_none());
}

/// GPUI keeps only the alpha of an icon. A CSS variable from a design board draws nothing.
#[test]
fn every_icon_takes_the_text_colour() {
    for icon in Icon::ALL {
        let text = std::str::from_utf8(Icon::bytes(icon.path()).unwrap()).unwrap();
        assert!(!text.contains("var("), "{icon:?}");
    }
}

fn corners(icon: Icon) -> Vec<(f32, f32)> {
    let text = std::str::from_utf8(Icon::bytes(icon.path()).unwrap()).unwrap();
    let path = text
        .split_once(" d=\"")
        .unwrap()
        .1
        .split('"')
        .next()
        .unwrap();
    let mut corners: Vec<(f32, f32)> = Vec::new();
    for part in path
        .split_inclusive(['M', 'L', 'l'])
        .collect::<Vec<_>>()
        .windows(2)
    {
        let is_relative = part[0].ends_with('l');
        let numbers = part[1].trim_end_matches(['M', 'L', 'l']).replace('-', " -");
        let numbers: Vec<f32> = numbers
            .split_whitespace()
            .map(|number| number.parse().unwrap())
            .collect();
        for at in numbers.as_chunks::<2>().0 {
            let from = corners.last().filter(|_| is_relative);
            let from = from.copied().unwrap_or_default();
            corners.push((from.0 + at[0], from.1 + at[1]));
        }
    }
    assert_eq!(corners.len(), 3, "{icon:?}: {path}");
    corners
}

const SIDE: f32 = 16.;

#[test]
fn the_down_chevron_mirrors_the_up_chevron() {
    let up = corners(Icon::ChevronUp);
    assert!(up[1].1 < up[0].1, "it points up");
    let mirrored: Vec<_> = up.iter().map(|(x, y)| (*x, SIDE - y)).collect();
    assert_eq!(corners(Icon::ChevronDown), mirrored);
}

#[test]
fn the_open_twisty_is_the_closed_one_turned_down() {
    let closed = corners(Icon::ChevronRight);
    assert!(closed[1].0 > closed[0].0, "it points to the right");
    let turned: Vec<_> = closed.iter().rev().map(|(x, y)| (SIDE - y, *x)).collect();
    assert_eq!(corners(Icon::TwistyOpen), turned);
}
