use super::*;

fn differ(a: &[u8], b: &[u8]) -> u64 {
    a.iter()
        .zip(b)
        .map(|(x, y)| (*x as i32 - *y as i32).unsigned_abs() as u64)
        .sum()
}

#[test]
fn every_artwork_differs_from_the_others() {
    let all = catalogue();
    assert_eq!(all.len(), PORTRAITS + LANDSCAPES);
    let arts: Vec<Vec<u8>> = all.par_iter().map(|&a| draw(a)).collect();
    for i in 0..arts.len() {
        for j in i + 1..arts.len() {
            assert!(
                differ(&arts[i], &arts[j]) > arts[i].len() as u64 * 6,
                "{:?} and {:?} look alike",
                all[i],
                all[j]
            );
        }
    }
}

#[test]
fn the_catalogue_has_every_kind_in_both_orientations() {
    let all = catalogue();
    for kind in KINDS {
        for landscape in [false, true] {
            assert!(
                all.iter()
                    .any(|a| a.kind == kind && a.landscape == landscape),
                "{kind:?} landscape {landscape}"
            );
        }
    }
}

#[test]
fn prints_near_each_other_show_different_artworks_of_their_orientation() {
    let mut prints = Vec::new();
    for floor in 0..2 {
        for side in [-5.0f32, 5.0] {
            for i in 0..20 {
                prints.push((
                    [side, 1.7 + 4.8 * floor as f32, 3.0 + 3.6 * i as f32],
                    i % 5 == 0,
                ));
            }
        }
    }
    let (used, chosen) = assign(&prints);
    for (i, a) in prints.iter().enumerate() {
        assert_eq!(used[chosen[i]].landscape, a.1);
        for (j, b) in prints.iter().enumerate().skip(i + 1) {
            let d =
                ((a.0[0] - b.0[0]).powi(2) + (a.0[1] - b.0[1]).powi(2) + (a.0[2] - b.0[2]).powi(2))
                    .sqrt();
            if chosen[i] == chosen[j] {
                assert!(
                    d > 25.0,
                    "prints {i} and {j} share an artwork {d:.1} m apart"
                );
            }
        }
    }
    for i in 1..20 {
        assert_ne!(used[chosen[i]].kind, used[chosen[i - 1]].kind, "{i}");
    }
}

#[test]
fn the_atlas_has_a_slot_for_each_artwork() {
    let arts: Vec<Artwork> = catalogue().into_iter().take(5).collect();
    let t = atlas(&arts);
    assert_eq!((t.width, t.height), (3 * SLOT_W, 2 * SLOT_H));
    let r = slot(4, 5);
    assert!(r[0] > 0.33 && r[2] < 0.67 && r[1] > 0.5, "{r:?}");
}

/// The marks of a brush are far smaller than the table of the noise reaches: where the
/// table repeats, up or across, the marks of a canvas do not. They lined up as bands.
#[test]
fn the_marks_of_an_artwork_do_not_repeat_in_bands() {
    let c = Ctx {
        seed: 48,
        n: noise(),
        aspect: 0.75,
        px: 1.0,
    };
    let repeat = NOISE as f32 / 1000.0;
    for salt in [17, 18, 19] {
        for (du, dv) in [(repeat, 0.0), (0.0, repeat)] {
            let change: f32 = (0..200)
                .map(|i| {
                    let (u, v) = (hash(i, 1) * 0.7, hash(i, 2) * 0.7);
                    let n = |u, v| c.n(u, v, 1000.0, 1000.0, salt);
                    (n(u, v) - n(u + du, v + dv)).abs()
                })
                .sum();
            assert!(change / 200.0 > 0.1, "salt {salt}: {}", change / 200.0);
        }
    }
}
