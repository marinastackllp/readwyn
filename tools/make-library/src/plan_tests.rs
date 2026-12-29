use super::*;

#[test]
fn genres_fill_every_section_and_a_series_keeps_one_genre() {
    let mut books = plan(3000, 5);
    let before = books.clone();
    with_genres(&mut books);
    for (a, b) in books.iter().zip(&before) {
        assert_eq!(
            BookPlan {
                tags: Vec::new(),
                pages: None,
                ..a.clone()
            },
            *b
        );
        assert_eq!(a.tags.len(), 1);
        assert!((24..=1400).contains(&a.pages.unwrap()));
    }
    let mut pages: Vec<u32> = books.iter().map(|b| b.pages.unwrap()).collect();
    pages.sort();
    assert!(
        (300..400).contains(&pages[pages.len() / 2]),
        "median {}",
        pages[pages.len() / 2]
    );
    for (genre, _, _) in GENRES {
        assert!(books.iter().any(|b| b.tags[0] == genre), "{genre}");
    }
    let mut series: std::collections::HashMap<&str, &str> = Default::default();
    for b in &books {
        if let Some((name, _)) = &b.series {
            assert_eq!(*series.entry(name).or_insert(&b.tags[0]), b.tags[0]);
        }
    }
    let mut again = plan(3000, 5);
    with_genres(&mut again);
    assert_eq!(again, books);
}

#[test]
fn plurals_are_english() {
    assert_eq!(plural("Theory"), "Theories");
    assert_eq!(plural("Witness"), "Witnesses");
    assert_eq!(plural("Map"), "Maps");
}

#[test]
fn the_plan_depends_only_on_the_size() {
    assert_eq!(plan(1000, 40), plan(1000, 40));
    assert_ne!(plan(100, 40)[0], plan(1000, 40)[0]);
}

#[test]
fn the_latest_book_is_the_same_text_at_the_same_place_in_each_size() {
    for n in [10, 100, 1000, 10_000] {
        let books = plan(n, 40);
        let latest = &books[n - 1];
        assert_eq!(latest.source, 0, "{n} books");
        assert_eq!(latest.progress, Some(LATEST_PROGRESS), "{n} books");
        assert_eq!(latest.status, Some(ReadingStatus::CurrentlyReading));
    }
}

#[test]
fn books_are_added_in_order() {
    let books = plan(10_000, 40);
    assert!(books.windows(2).all(|w| w[0].added < w[1].added));
    assert!(books.iter().all(|b| b.source < 40));
}

#[test]
fn the_shares_hold_in_a_large_library() {
    let books = plan(10_000, 40);
    let share =
        |f: &dyn Fn(&BookPlan) -> bool| books.iter().filter(|b| f(b)).count() as f64 / 10_000.;
    assert!((share(&|b| b.status == Some(ReadingStatus::Read)) - 0.30).abs() < 0.01);
    assert!((share(&|b| b.status.is_none()) - 0.28).abs() < 0.01);
    assert!((share(&|b| !b.shelves.is_empty()) - 0.35).abs() < 0.03);
    assert!((share(&|b| b.series.is_some()) - 0.25).abs() < 0.03);
    assert!((share(&|b| !b.highlights.is_empty()) - 0.12).abs() < 0.04);
    assert!(share(&|b| b.language == "en") > 0.75);
}

#[test]
fn each_book_has_its_own_cover_of_the_size_of_a_real_one() {
    let books = plan(10_000, 40);
    let covers: std::collections::BTreeSet<u64> = books.iter().map(|b| b.cover.seed).collect();
    assert_eq!(covers.len(), books.len());
    for book in books {
        let (width, height) = (book.cover.width, book.cover.height);
        assert!(
            width >= 600 && height * 10 >= width * 14,
            "{width} x {height}"
        );
    }
}
