use std::path::Path;

use ryn_repo_rules::{read, root, toml_of, tracked_files};

fn page_files(root: &Path) -> Vec<String> {
    tracked_files(root)
        .into_iter()
        .filter(|p| {
            (p.starts_with("site/content/") && p.ends_with(".md"))
                || (p.starts_with("site/templates/") && p.ends_with(".html"))
        })
        .collect()
}

fn sentences(line: &str) -> Vec<String> {
    line.replace('’', "'")
        .to_lowercase()
        .split_inclusive(". ")
        .map(|s| s.trim().to_owned())
        .collect()
}

const MISSES_AN_MTP_KINDLE: [&[&str]; 17] = [
    &["readwyn reads a kindle only"],
    &["readwyn works with a kindle only"],
    &["readwyn", "a kindle only when"],
    &["readwyn", "syncs only with a kindle that"],
    &["readwyn works only with a kindle"],
    &["readwyn", "does not find", "newest kindles"],
    &["kindles that readwyn does not find"],
    &["readwyn does not find them"],
    &["readwyn", "only way", "read"],
    &["only a kindle that", "mounts"],
    &["needs a kindle that", "mounts"],
    &["out of readwyn's reach"],
    &["readwyn", "kindle", "can't see"],
    &["mtp", "can't sync"],
    &["readwyn works with", "earlier ones"],
    &["readwyn", "not the 2024"],
    &["mtp", "readwyn shows nothing"],
];

fn misses_an_mtp_kindle(line: &str) -> bool {
    let line_of_a_device = ["Kindle", "Tolino"].iter().any(|d| line.contains(d));
    line_of_a_device
        && sentences(line).iter().any(|sentence| {
            MISSES_AN_MTP_KINDLE
                .iter()
                .any(|parts| parts.iter().all(|part| sentence.contains(part)))
        })
}

#[test]
fn no_page_says_that_readwyn_misses_an_e_reader_over_mtp() {
    let Some(root) = root() else { return };
    let mut faults = Vec::new();
    for path in page_files(&root) {
        for (n, line) in read(&root, &path).lines().enumerate() {
            if misses_an_mtp_kindle(line) {
                faults.push(format!("{path}:{}", n + 1));
            }
        }
    }
    for page in [
        "connect-your-kobo-or-kindle",
        "send-books-to-a-kindle-and-sync-it",
        "when-your-e-reader-does-not-show-up-or-sync",
    ] {
        let path = format!("site/content/help/{page}.md");
        if !read(&root, &path).contains("Readwyn finds them over USB") {
            faults.push(format!("{path} does not say that Readwyn finds them"));
        }
    }
    assert!(
        faults.is_empty(),
        "Readwyn finds and syncs the Kindles and the Tolinos that connect over MTP \
         (crates/ryn-core/tests/checks/mtp.rs), so no page says that it needs a drive: {faults:?}"
    );
}

#[test]
fn a_kobo_with_unknown_firmware_still_gives_what_the_site_says_that_it_reads() {
    let Some(root) = root() else { return };
    let data = toml_of(&root, "site/data/e-readers.toml");
    let kobo = data["family"]
        .as_array()
        .and_then(|families| families.iter().find(|f| f["id"].as_str() == Some("kobo")))
        .expect("the Kobo is a family of the site");
    let lines: Vec<&str> = kobo["lines"]
        .as_array()
        .expect("lines")
        .iter()
        .filter_map(|line| line["name"].as_str())
        .collect();
    assert_eq!(lines, ["3.19 to 6.0", "Before 3.19", "After 6.0"]);
    let mut faults = Vec::new();
    for row in kobo["rows"].as_array().expect("rows") {
        let cells: Vec<&str> = row["in"]
            .as_array()
            .expect("in")
            .iter()
            .filter_map(|cell| cell.as_str())
            .collect();
        // A row with "From" needs a table or a column that no firmware before 3.19 has.
        let before = if cells[0] == "yes" { "unc" } else { "no" };
        if cells[1..] != [before, "unc"] {
            faults.push(format!("{}: {cells:?}", row["what"]));
        }
    }
    assert!(
        faults.is_empty(),
        "the layout check of a Kobo (crates/ryn-kobo/src/layout.rs) stops only the writes, so the \
         site calls no read of an unknown firmware unsupported: {faults:?}"
    );
}

#[test]
fn the_manual_says_what_stores_a_typed_note() {
    let Some(root) = root() else { return };
    let page = read(&root, "site/content/help/add-a-note-to-a-passage.md");
    let stores = sentences(&page).into_iter().any(|sentence| {
        [
            "click outside the note field",
            "turn the page",
            "jump",
            "close the book",
            "saves the note",
        ]
        .iter()
        .all(|part| sentence.contains(part))
    });
    assert!(
        stores,
        "site/content/help/add-a-note-to-a-passage.md names each action that saves a typed note \
         (close_popovers and leave_popovers in crates/ryn-ui/src/reader/)"
    );
}

#[test]
fn the_manual_gives_each_place_that_changes_the_colour_of_a_highlight() {
    let Some(root) = root() else { return };
    let page = read(&root, "site/content/help/change-or-delete-a-highlight.md");
    assert!(
        !page.contains("colour only in the book") && page.contains("\"Colour: Yellow\""),
        "site/content/help/change-or-delete-a-highlight.md names the colour button of the tab \
         \"Highlights\" (crates/ryn-ui/src/book/highlights.rs)"
    );
}

#[test]
fn the_manual_says_that_goodreads_takes_a_part_of_a_star() {
    let Some(root) = root() else { return };
    let page = read(
        &root,
        "site/content/help/sync-your-reading-with-goodreads.md",
    );
    assert!(
        !page.contains("whole stars") && page.contains("3.5 stars goes there as 3.5"),
        "site/content/help/sync-your-reading-with-goodreads.md: the sync sends a rating in quarter \
         stars (stars_number in crates/ryn-api/src/rating.rs)"
    );
}

#[test]
fn each_page_gives_the_3d_library_on_each_system() {
    let Some(root) = root() else { return };
    let mut places = 0;
    let mut faults = Vec::new();
    for path in page_files(&root) {
        for (n, line) in read(&root, &path).lines().enumerate() {
            if !line.contains("3D library") {
                continue;
            }
            for sentence in sentences(line).iter().filter(|s| s.starts_with("on macos")) {
                places += 1;
                if !sentence.contains("windows") {
                    faults.push(format!("{path}:{}: {sentence}", n + 1));
                }
            }
        }
    }
    assert!(places >= 2, "{places} pages give the systems");
    assert!(
        faults.is_empty(),
        "the 3D library is on each system (AVAILABLE in crates/ryn-view/src/library3d/mod.rs): \
         {faults:?}"
    );
}

#[test]
fn no_page_gives_a_click_with_a_key_for_a_part_of_a_star() {
    let Some(root) = root() else { return };
    let mut faults = Vec::new();
    for path in page_files(&root) {
        for (n, line) in read(&root, &path).lines().enumerate() {
            let wrong = sentences(line).iter().any(|sentence| {
                sentence.contains("star")
                    && ["⌥-click", "alt-click", "option-click"]
                        .iter()
                        .any(|click| sentence.contains(click))
            });
            if wrong {
                faults.push(format!("{path}:{}", n + 1));
            }
        }
    }
    let page = read(&root, "site/content/help/rate-and-review-a-book.md");
    if !page.contains("by a quarter star") {
        faults.push("the manual does not give the quarter stars".to_owned());
    }
    assert!(
        faults.is_empty(),
        "a plain click on a part of a star sets quarter stars, and no key changes the click \
         (review_stars in crates/ryn-ui/src/book/review.rs): {faults:?}"
    );
}
