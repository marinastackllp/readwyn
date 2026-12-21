use super::*;

/// A cover of 36 x 54 pixels: `main` with a band of `band` over `rows` rows and a
/// title block of `title` in the middle.
fn cover(main: [u8; 3], band: [u8; 3], rows: usize, title: [u8; 3]) -> Vec<[u8; 3]> {
    let mut pixels = Vec::new();
    for y in 0..54 {
        for x in 0..36 {
            pixels.push(if y < rows {
                band
            } else if (20..30).contains(&y) && (8..28).contains(&x) {
                title
            } else {
                main
            });
        }
    }
    pixels
}

#[test]
fn the_spine_takes_the_main_colour_of_the_cover() {
    let navy = [20, 30, 80];
    let pixels = cover(navy, [230, 200, 40], 10, [250, 250, 250]);
    assert_eq!(cover_color(&pixels), Some(Rgb(20, 30, 80)));
    let cream = [240, 232, 210];
    let pixels = cover(cream, [30, 30, 30], 18, [180, 20, 20]);
    assert_eq!(cover_color(&pixels), Some(Rgb(240, 232, 210)));
}

#[test]
fn the_groups_hold_every_pixel_and_the_largest_is_the_spine_colour() {
    let navy = [20, 30, 80];
    let pixels = cover(navy, [230, 200, 40], 10, [250, 250, 250]);
    let groups = color_groups(&pixels);
    assert_eq!(groups.len(), GROUPS);
    assert_eq!(groups.iter().map(|g| g.pixels).sum::<usize>(), pixels.len());
    let largest = groups.iter().max_by_key(|g| g.pixels).unwrap();
    assert_eq!(Some(largest.color), cover_color(&pixels));
    // The band (360 pixels) and the title (200 pixels) are groups of their own.
    assert!(
        groups
            .iter()
            .any(|g| g.color == Rgb(230, 200, 40) && g.pixels == 360)
    );
    assert!(
        groups
            .iter()
            .any(|g| g.color == Rgb(250, 250, 250) && g.pixels == 200)
    );
    assert!(color_groups(&[]).is_empty());
}

fn book(id: u64, language: Option<&str>, pages: Option<u32>) -> Library3dBook {
    let mut b = crate::order::tests::book(id, "T", "A B", ryn_api::Genre::Fantasy);
    b.language = language.map(str::to_string);
    b.pages = pages;
    b
}

#[test]
fn english_and_most_languages_run_from_the_head_to_the_tail() {
    for language in [
        None,
        Some("eng"),
        Some("en"),
        Some("en-GB"),
        Some("rus"),
        Some("pol"),
        Some("und"),
        Some(""),
    ] {
        for id in 0..300 {
            assert_eq!(
                spine_direction(&book(id, language, None)),
                SpineDirection::TopToBottom,
                "{language:?}"
            );
        }
    }
}

#[test]
fn languages_of_mainland_europe_run_from_the_tail_for_60_percent_of_the_books() {
    let languages = [
        "ger", "deu", "de", "de-AT", "DE_ch", "fre", "fra", "fr-CA", "dut", "nld", "nl", "dan",
        "da", "swe", "sv", "nor", "nob", "nno", "no", "nb", "nn", "spa", "es", "es-419", "ita",
        "it", "por", "pt", "pt-BR",
    ];
    for language in languages {
        let mut up = 0;
        for id in 0..2000 {
            let b = book(id, Some(language), Some(250));
            let d = spine_direction(&b);
            assert!(
                matches!(d, SpineDirection::TopToBottom | SpineDirection::BottomToTop),
                "{language} {d:?}"
            );
            assert_eq!(spine_direction(&b), d);
            if d == SpineDirection::BottomToTop {
                up += 1;
            }
        }
        assert!((1100..1300).contains(&up), "{language}: {up}");
    }
    // The choice of a book does not depend on the code of its language.
    assert_eq!(
        spine_direction(&book(7, Some("ger"), None)),
        spine_direction(&book(7, Some("de"), None))
    );
}

#[test]
fn japanese_and_chinese_run_upright() {
    for language in ["jpn", "ja", "chi", "zho", "zh", "zh-Hant", "zh-TW", "ZH_cn"] {
        for id in 0..100 {
            assert_eq!(
                spine_direction(&book(id, Some(language), None)),
                SpineDirection::Upright,
                "{language}"
            );
        }
    }
}

#[test]
fn a_book_of_fewer_than_80_pages_has_no_text_on_its_spine() {
    for language in [None, Some("ger"), Some("jpn")] {
        for id in 0..100 {
            assert_eq!(
                spine_direction(&book(id, language, Some(79))),
                SpineDirection::Blank
            );
            assert_ne!(
                spine_direction(&book(id, language, Some(80))),
                SpineDirection::Blank
            );
            // A book without a page count has 300 pages.
            assert_ne!(
                spine_direction(&book(id, language, None)),
                SpineDirection::Blank
            );
        }
    }
}

#[test]
fn the_same_cover_gives_the_same_colour() {
    let mut pixels = Vec::new();
    for i in 0..(36 * 54) {
        let v = (i * 37 % 251) as u8;
        pixels.push([v, v.wrapping_mul(3), 255 - v]);
    }
    let first = cover_color(&pixels);
    assert!(first.is_some());
    assert_eq!(cover_color(&pixels), first);
    assert_eq!(cover_color(&[]), None);
    assert_eq!(cover_color(&[[9, 8, 7]]), Some(Rgb(9, 8, 7)));
}
