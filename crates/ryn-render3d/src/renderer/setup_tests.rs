use super::*;
use crate::{ColorSpace, Compressed, Texture};

fn compressed(levels: Vec<usize>) -> (Texture, Compressed) {
    let c = Compressed {
        levels: levels.into_iter().map(|n| vec![0; n]).collect(),
        mean: [0.5; 3],
    };
    (
        Texture::rgba(8, 4, vec![0; 8 * 4 * 4], ColorSpace::Linear),
        c,
    )
}

#[test]
fn the_levels_of_a_compressed_texture_halve_and_end_with_its_size() {
    // 8 × 4 has 4 levels: 2 blocks, 1, 1, 1. The fifth level has no place.
    let (t, c) = compressed(vec![32, 16, 16, 16, 16]);
    let levels = astc_levels(&t, &c).unwrap();
    let sizes: Vec<_> = levels.iter().map(|l| (l.width, l.height)).collect();
    assert_eq!(sizes, vec![(8, 4), (4, 2), (2, 1), (1, 1)]);
}

#[test]
fn a_level_of_a_wrong_size_is_an_error() {
    let (t, c) = compressed(vec![32, 15]);
    let e = astc_levels(&t, &c).err().unwrap();
    assert_eq!(e.0, "level 1: 15 bytes for 4 × 2 texels");
}

#[test]
fn a_compressed_texture_without_levels_is_an_error() {
    let (t, c) = compressed(vec![]);
    assert!(check_astc(&t, &c).is_err());
}

#[test]
fn pixels_of_a_wrong_size_are_an_error() {
    let mut t = Texture::rgba(2, 2, vec![0; 16], ColorSpace::Linear);
    assert!(check_rgba(&t).is_ok());
    t.rgba.pop();
    assert!(check_rgba(&t).is_err());
}
