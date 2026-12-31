use super::*;

#[test]
fn every_artwork_differs_from_the_others() {
    let all = catalogue();
    assert_eq!(all.len(), PORTRAITS + LANDSCAPES);
    let samples: Vec<Vec<u8>> = all
        .iter()
        .map(|&a| {
            let colour = painter(a);
            (4..SLOT_H)
                .step_by(48)
                .flat_map(|y| (4..SLOT_W).step_by(48).map(move |x| (x, y)))
                .flat_map(|(x, y)| colour(x, y))
                .collect()
        })
        .collect();
    for i in 0..samples.len() {
        for j in i + 1..samples.len() {
            let (a, b) = (&samples[i], &samples[j]);
            let sum: u64 = a.iter().zip(b).map(|(x, y)| x.abs_diff(*y) as u64).sum();
            assert!(
                sum > a.len() as u64 * 6,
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
fn the_slot_of_an_artwork_shows_the_whole_artwork_and_no_other() {
    let count = 5;
    let size = (SLOT_W * SLOT_H * 3) as usize;
    let drawn: Vec<_> = (0..count)
        .map(|k| std::sync::Arc::new(vec![10 + 40 * k as u8; size]))
        .collect();
    let t = pack(&drawn);
    assert_eq!(t.rgba.len(), (t.width * t.height * 4) as usize);
    for k in 0..count {
        let [u0, v0, u1, v1] = slot(k, count);
        let (x0, x1) = (u0 * t.width as f32, u1 * t.width as f32);
        let (y0, y1) = (v0 * t.height as f32, v1 * t.height as f32);
        assert!(x1 - x0 > SLOT_W as f32 * 0.95 && y1 - y0 > SLOT_H as f32 * 0.95);
        // The filter of the texture also reads the pixels beside the edge.
        for y in [y0 - 1.0, (y0 + y1) / 2.0, y1 + 1.0] {
            for x in [x0 - 1.0, (x0 + x1) / 2.0, x1 + 1.0] {
                let i = ((y as u32 * t.width + x as u32) * 4) as usize;
                assert_eq!(t.rgba[i], 10 + 40 * k as u8, "artwork {k} at {x} {y}");
            }
        }
    }
}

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

#[test]
fn the_noise_of_the_artworks_has_no_stripes() {
    for (dx, dy) in [(24.0, 0.0), (0.0, 24.0)] {
        let change: f32 = (0..200)
            .map(|i| {
                let (x, y) = (hash(i, 1) * 256.0, hash(i, 2) * 256.0);
                (noise().at(x, y) - noise().at(x + dx, y + dy)).abs()
            })
            .sum();
        assert!(change / 200.0 > 0.1, "{dx} {dy}: {}", change / 200.0);
    }
}
