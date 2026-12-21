use super::*;
use crate::order::tests::book;
use crate::physical::{book_size, shelf_jitter};
use ryn_api::Genre;

fn items(n: usize, pages: u32) -> Vec<Item> {
    (0..n)
        .map(|i| {
            let mut b = book(i as u64 + 1, "T", "A B", Genre::LiteraryFiction);
            b.pages = Some(pages);
            Item {
                size: book_size(&b, Genre::LiteraryFiction),
                jitter: shelf_jitter(&b),
            }
        })
        .collect()
}

#[test]
fn a_run_spreads_its_books_and_leaves_the_last_shelf_about_half_full() {
    let books = items(60, 300);
    let shelves = section_shelves(&books, SHELF_FILL);
    let list = top_down([(0, shelves)]);
    let mut out = Vec::new();
    layout_run(&books, &list, &mut out);
    let mut per = vec![0.0; shelves];
    for (p, item) in out.iter().zip(&books) {
        let k = list.iter().position(|s| *s == p.shelf).unwrap();
        per[k] += footprint(&item.size);
        assert!(p.x + item.size.thickness / 2.0 < BAY_WIDTH - SIDE);
    }
    let last = per[shelves - 1] / SHELF_LENGTH;
    assert!((0.2..0.8).contains(&last), "{per:?}");
    // The order of the books is the order of the shelves, left to right.
    for w in out.windows(2) {
        let (a, b) = (w[0], w[1]);
        let ka = list.iter().position(|s| *s == a.shelf).unwrap();
        let kb = list.iter().position(|s| *s == b.shelf).unwrap();
        assert!(kb > ka || (kb == ka && b.x > a.x));
    }
}

#[test]
fn whole_shelf_sections_need_enough_shelves() {
    let books = items(30, 300);
    let sections = vec![
        SectionRun {
            text: "A".into(),
            range: 0..10,
        },
        SectionRun {
            text: "B".into(),
            range: 10..30,
        },
    ];
    let list = top_down([(0, 7)]);
    let (placed, parts) = layout_shelf_sections(&books, &sections, &list, SHELF_FILL).unwrap();
    assert_eq!(placed.len(), 30);
    assert_eq!(parts[0].range, 0..10);
    // The second section starts on a shelf of its own.
    assert!(placed[10].shelf != placed[9].shelf);
    assert!(layout_shelf_sections(&books, &sections, &list[..1], SHELF_FILL).is_none());
}

#[test]
fn a_nook_section_shares_a_shelf_when_it_fits_with_its_spare_space() {
    let books = items(12, 200);
    let sections = vec![
        SectionRun {
            text: "A".into(),
            range: 0..6,
        },
        SectionRun {
            text: "B".into(),
            range: 6..12,
        },
    ];
    let list = top_down([(0, 7)]);
    let p = pack_nook(&books, &sections, &list).unwrap();
    assert!(p.placed.iter().all(|q| q.shelf == list[0] && !q.tight));
    assert_eq!(p.labels.len(), 2);
    assert_eq!(p.bookends.len(), 2);
}
