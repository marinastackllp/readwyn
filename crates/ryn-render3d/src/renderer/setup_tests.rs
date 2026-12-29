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
    for (width, height, bytes, fault) in [
        (2, 2, 16, None),
        (2, 2, 15, Some("15 bytes for 2 × 2 pixels")),
        (2, 2, 17, Some("17 bytes for 2 × 2 pixels")),
        (0, 2, 0, Some("0 bytes for 0 × 2 pixels")),
        (2, 0, 0, Some("0 bytes for 2 × 0 pixels")),
    ] {
        let t = Texture::rgba(width, height, vec![0; bytes], ColorSpace::Linear);
        let found = check_rgba(&t).err().map(|e| e.0);
        assert_eq!(found.as_deref(), fault);
    }
}
