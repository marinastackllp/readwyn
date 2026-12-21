use super::*;
use crate::order::tests::book;

fn with_pages(mut b: Library3dBook, pages: Option<u32>) -> Library3dBook {
    b.pages = pages;
    b
}

#[test]
fn a_book_has_the_same_size_each_time() {
    let b = with_pages(
        book(42, "Dune", "Frank Herbert", Genre::ScienceFiction),
        Some(412),
    );
    assert_eq!(book_size(&b, b.genre), book_size(&b, b.genre));
    assert_eq!(shelf_jitter(&b), shelf_jitter(&b));
}

#[test]
fn the_height_varies_by_at_most_two_and_a_half_percent() {
    let mut heights = Vec::new();
    for id in 0..2000 {
        let b = book(id, "T", "A B", Genre::Fantasy);
        let size = book_size(&b, b.genre);
        let h = size.format.size().height;
        assert!(size.height <= MAX_HEIGHT);
        assert!(
            (size.height / h - 1.0).abs() <= HEIGHT_VARIATION + 1e-9,
            "{} vs {h}",
            size.height
        );
        heights.push(size.height / h);
    }
    let lo = heights.iter().cloned().fold(f64::MAX, f64::min);
    let hi = heights.iter().cloned().fold(f64::MIN, f64::max);
    assert!(lo < 0.98 && hi > 1.02, "{lo} {hi}");
}

#[test]
fn the_thickness_comes_from_the_page_count_else_300_pages() {
    let size = |pages| {
        let b = with_pages(book(5, "T", "A B", Genre::Romance), pages);
        book_size(&b, b.genre)
    };
    let none = size(None);
    let three = size(Some(300));
    let six = size(Some(600));
    assert_eq!(none.thickness, three.thickness);
    let f = three.format.size();
    assert!((three.thickness - (300.0 * f.paper_mm + f.cover_mm) / 1000.0).abs() < 1e-12);
    assert!(six.thickness > 1.9 * three.thickness - f.cover_mm / 1000.0);
    assert!(
        (0.015..0.025).contains(&three.thickness),
        "{}",
        three.thickness
    );
}

#[test]
fn a_printed_spine_sets_the_thickness_within_its_limits() {
    let size = |ratio: Option<f32>| {
        let mut b = with_pages(book(5, "T", "A B", Genre::Romance), Some(300));
        b.spine_ratio = ratio;
        book_size(&b, b.genre)
    };
    let pages = size(None);
    let ratio = 95.0 / 480.0;
    let printed = size(Some(ratio));
    assert_eq!(printed.height, pages.height);
    assert_eq!(printed.format, pages.format);
    assert!(
        (printed.thickness - printed.height * f64::from(ratio)).abs() < 1e-9,
        "{} {}",
        printed.thickness,
        printed.height
    );
    assert_eq!(size(Some(0.001)).thickness, MIN_SPINE_THICKNESS);
    assert_eq!(size(Some(0.9)).thickness, MAX_SPINE_THICKNESS);
    assert_eq!((MIN_SPINE_THICKNESS, MAX_SPINE_THICKNESS), (0.006, 0.080));
    for bad in [0.0, -0.2, f32::NAN, f32::INFINITY] {
        assert_eq!(size(Some(bad)).thickness, pages.thickness, "{bad}");
    }
}

#[test]
fn manga_comics_and_childrens_books_have_their_own_formats() {
    for id in 0..200 {
        let manga = book(id, "T", "A B", Genre::Manga);
        assert_eq!(format_of(&manga, Genre::Manga), Format::Manga);
        let comic = book(id, "T", "A B", Genre::Comics);
        assert_eq!(format_of(&comic, Genre::Comics), Format::Comic);
        let picture = with_pages(book(id, "T", "A B", Genre::Childrens), Some(32));
        assert_eq!(format_of(&picture, Genre::Childrens), Format::Picture);
        let chapter = with_pages(book(id, "T", "A B", Genre::Childrens), Some(180));
        assert_eq!(format_of(&chapter, Genre::Childrens), Format::Junior);
    }
    let trade = Format::Trade.size();
    for f in [Format::Picture, Format::Junior] {
        let s = f.size();
        assert!(s.height < trade.height);
        assert!(s.depth / s.height > trade.depth / trade.height);
    }
}

#[test]
fn other_books_are_paperbacks_or_hardcovers_and_long_books_are_more_often_hard() {
    let mut hard_short = 0;
    let mut hard_long = 0;
    for id in 0..2000 {
        let short = with_pages(book(id, "T", "A B", Genre::LiteraryFiction), Some(200));
        let long = with_pages(book(id, "T", "A B", Genre::LiteraryFiction), Some(900));
        for (b, count) in [(&short, &mut hard_short), (&long, &mut hard_long)] {
            let f = format_of(b, b.genre);
            assert!(matches!(
                f,
                Format::Pocket
                    | Format::MassMarket
                    | Format::Trade
                    | Format::Hardcover
                    | Format::Large
            ));
            if f.size().hard {
                *count += 1;
            }
        }
    }
    assert!(hard_short > 400, "{hard_short}");
    assert!(hard_long > hard_short + 200, "{hard_long} {hard_short}");
}

#[test]
fn a_series_book_takes_the_format_rules_of_its_section() {
    // A Young adult book in the Fantasy section of its series follows Fantasy.
    let b = book(9, "T", "A B", Genre::Childrens);
    assert_ne!(format_of(&b, Genre::Fantasy), Format::Junior);
}

#[test]
fn the_lean_the_gap_and_the_inset_stay_in_their_ranges() {
    let mut leans = Vec::new();
    for id in 0..3000 {
        let j = shelf_jitter(&book(id, "T", "A B", Genre::History));
        assert!(j.lean(false).abs() <= MAX_LEAN_DEG.to_radians() + 1e-12);
        assert!(j.lean(true).abs() <= MAX_LEAN_TIGHT_DEG.to_radians() + 1e-12);
        assert!((0.0006..=0.0028).contains(&j.gap(false)));
        assert!((0.0003..=0.0009).contains(&j.gap(true)));
        assert!((0.005..0.02).contains(&j.inset));
        assert_eq!(j.pull, 0.0);
        leans.push(j.lean(false));
    }
    let mean = leans.iter().sum::<f64>() / leans.len() as f64;
    assert!(mean.abs() < 0.05_f64.to_radians(), "{mean}");
}

#[test]
fn the_book_being_read_stands_straight_and_forward() {
    let mut b = book(3, "T", "A B", Genre::History);
    b.status = Some(ReadingStatus::CurrentlyReading);
    let j = shelf_jitter(&b);
    assert_eq!(j.lean(false), 0.0);
    assert_eq!(j.pull, 0.04);
    assert_eq!(j.inset, 0.012);
}
