use ryn_fixtures::books::{BookSpec, cover_jpeg, epub};

use super::*;

const PAGES: usize = 40;
const LIMIT: usize = 8 * 1024;

fn pages_with_a_picture(title: &str, picture: &str) -> MergeBook {
    let mut spec = BookSpec::new(title, "An Author");
    spec.chapters = vec![vec!["Words.".to_owned()]; PAGES];
    spec.toc = vec![(0, "One".to_owned())];
    spec.images = vec![(picture.to_owned(), cover_jpeg([1, 2, 3], [4, 5, 6]))];
    spec.blocks = (0..PAGES)
        .map(|page| {
            let image = format!("<p><img src=\"../images/{picture}\" alt=\"\"/></p>");
            (page, 0, image)
        })
        .collect();
    MergeBook {
        epub: epub(&spec),
        title: title.to_owned(),
        cover: None,
    }
}

/// The merge keeps one copy of equal pictures, so pages of the second book name the long path.
#[test]
fn sec_a_long_path_in_many_pages_adds_at_most_the_limit_to_a_merge() {
    let long = format!("{}.jpg", "f".repeat(1_000));
    let books = [
        pages_with_a_picture("Long", &long),
        pages_with_a_picture("Short", "p.jpg"),
    ];
    let merged = merge_within(&books, &MergeOptions::default(), &NewPaths::at_most(LIMIT)).unwrap();
    let files = crate::opf::read_zip(&merged).unwrap();
    let named = files
        .iter()
        .filter(|(name, _)| name.starts_with("book-2/"))
        .filter(|(_, page)| decode_text_file(page).contains(&long))
        .count();
    assert_eq!(
        named,
        LIMIT.div_ceil(long.len()),
        "pages name the long path"
    );
}
