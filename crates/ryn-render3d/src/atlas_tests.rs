use super::*;

#[test]
fn the_mip_levels_of_a_slot_halve_down_to_four_pixels() {
    let levels = mip_layout(128, 1024, 1);
    assert_eq!(
        levels.iter().map(|l| (l.1, l.2)).collect::<Vec<_>>(),
        vec![
            (128, 1024),
            (64, 512),
            (32, 256),
            (16, 128),
            (8, 64),
            (4, 32)
        ]
    );
    for l in &levels {
        assert_eq!(l.0 % crate::spine_image::ALIGN, 0);
    }
}

#[test]
fn mips_average_their_four_pixels() {
    let levels = mip_layout(8, 8, 1);
    let mut base = vec![0u8; 64];
    base[0] = 255;
    base[1] = 255;
    let mut out = vec![0u8; layout_size(&levels, 1) as usize];
    write_mips(&base, &levels, &mut out);
    let l1 = levels[1].0 as usize;
    assert_eq!(out[l1], 128);
    assert_eq!(out[l1 + 1], 0);
}
