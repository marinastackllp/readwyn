use super::*;

#[test]
fn the_space_of_the_byte_level_bpe_is_g_with_a_dot() {
    let map = byte_of_char();
    assert_eq!(map.len(), 256);
    assert_eq!(map.get(&'Ġ'), Some(&b' '));
    assert_eq!(map.get(&'a'), Some(&b'a'));
    assert_eq!(map.get(&'Ċ'), Some(&b'\n'));
}

#[test]
fn the_mel_filters_are_triangles_that_rise_in_frequency() {
    for n_mels in [80, 128] {
        let f = mel_filters(n_mels);
        assert_eq!(f.len(), n_mels * 201);
        assert!(f.iter().all(|&v| v >= 0.0));
        let peaks: Vec<usize> = (0..n_mels)
            .map(|m| {
                let row = &f[m * 201..(m + 1) * 201];
                (0..201)
                    .max_by(|&a, &b| row[a].total_cmp(&row[b]))
                    .unwrap_or(0)
            })
            .collect();
        assert!(peaks.windows(2).all(|p| p[0] <= p[1]));
        assert!(peaks[n_mels - 1] > 150);
    }
}
