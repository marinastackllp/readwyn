use std::path::{Path, PathBuf};
use std::time::Duration;

use ryn_fixtures::books::{BookSpec, cover_jpeg_sized, epub};
use ryn_quicklook::{Length, Preview, PreviewError, read, read_within};

fn corpus(name: &str) -> Option<PathBuf> {
    ryn_test_rules::private::file(&format!("corpus/{name}"))
}

/// Not `TIME_LIMIT`: a debug build on a busy server can pass it, and the preview then has no first
/// lines.
const LIMIT: Duration = Duration::from_secs(120);

fn preview(name: &str) -> Option<Preview> {
    let preview =
        read_within(&corpus(name)?, LIMIT).unwrap_or_else(|error| panic!("{name}: {error}"));
    Some(preview)
}

fn cover_size(preview: &Preview) -> (u32, u32) {
    let bytes = preview.cover.as_deref().expect("a cover");
    let image = image::load_from_memory(bytes).expect("the cover decodes");
    (image.width(), image.height())
}

fn row<'a>(rows: &'a [(&'static str, String)], label: &str) -> Option<&'a str> {
    rows.iter()
        .find(|(name, _)| *name == label)
        .map(|(_, value)| value.as_str())
}

const PROSE: &str = "It was the best of times, it was the worst of times, it was the age of wisdom, and it was the age of foolishness.";

fn preview_of_epub(spec: &BookSpec) -> Preview {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("book.epub");
    let bytes = epub(spec);
    std::fs::write(&path, &bytes).unwrap();
    let preview = read_within(&path, LIMIT).unwrap();
    assert_eq!(preview.size, bytes.len() as u64);
    preview
}

#[test]
fn an_epub_gives_each_detail_of_the_board() {
    let mut spec = BookSpec::new("Leaves of Grass", "Walt Whitman");
    let cover = cover_jpeg_sized([200, 180, 90], [20, 40, 80], 60, 90);
    spec.cover = Some(cover.clone());
    let licence = "Produced by a volunteer of Project Gutenberg".to_owned();
    spec.chapters = vec![vec![licence, PROSE.to_owned()], vec![PROSE.to_owned(); 60]];
    let preview = preview_of_epub(&spec);
    assert_eq!(preview.title, "Leaves of Grass");
    assert_eq!(preview.authors, ["Walt Whitman"]);
    assert_eq!(preview.format, "EPUB");
    assert_eq!(preview.length, Some(Length::Words(spec.word_count())));
    assert_eq!(preview.language.as_deref(), Some("English"));
    assert_eq!(preview.publisher, None);
    assert!(
        preview.cover == Some(cover),
        "the cover is the file of the book"
    );
    let lines = preview.first_lines.expect("first lines");
    assert_eq!(lines, [PROSE; 3].join(" "));
}

#[test]
fn a_tamil_epub_names_its_language_and_its_publisher() {
    let line = ["பொன்னியின் செல்வன் என்னும் புதினம்"; 4].join(" ");
    let mut spec = BookSpec::new("பொன்னியின் செல்வன்", "கல்கி");
    spec.language = "ta".to_owned();
    spec.publisher = Some("FreeTamilEbooks.com".to_owned());
    spec.chapters = vec![vec![line.clone()]];
    let preview = preview_of_epub(&spec);
    assert_eq!(preview.title, "பொன்னியின் செல்வன்");
    assert_eq!(preview.language.as_deref(), Some("Tamil"));
    assert_eq!(preview.publisher.as_deref(), Some("FreeTamilEbooks.com"));
    assert_eq!(preview.first_lines, Some(line));
}

#[test]
fn a_mobi_gives_its_details() {
    let Some(preview) = preview("mobi6/the-wonderful-wizard-of-oz-pg55.mobi") else {
        return;
    };
    assert_eq!(preview.title, "The Wonderful Wizard of Oz");
    assert_eq!(preview.authors, ["L. Frank Baum"]);
    assert_eq!(preview.format, "MOBI");
    assert!(
        matches!(preview.length, Some(Length::Words(n)) if (39_000..46_000).contains(&n)),
        "{:?}",
        preview.length
    );
    assert_eq!(preview.language.as_deref(), Some("English"));
    assert!(preview.first_lines.is_some());
}

#[test]
fn an_azw3_says_azw3_and_gives_its_details() {
    let Some(preview) = preview("azw3/heart-of-darkness-pg219.azw3") else {
        return;
    };
    assert_eq!(preview.title, "Heart of Darkness");
    assert_eq!(preview.authors, ["Joseph Conrad"]);
    assert_eq!(preview.format, "AZW3");
    assert!(
        matches!(preview.length, Some(Length::Words(n)) if (38_000..43_000).contains(&n)),
        "{:?}",
        preview.length
    );
    let lines = preview.first_lines.as_deref().expect("first lines");
    assert!(!lines.contains("Gutenberg"), "{lines}");
}

#[test]
fn a_comic_shows_its_first_page_and_counts_its_pages_without_first_lines() {
    let Some(preview) = preview("comics/the-lantern-keeper-1.cbz") else {
        return;
    };
    assert_eq!(preview.format, "CBZ");
    assert_eq!(preview.length, Some(Length::Pages(10)));
    assert!(preview.first_lines.is_none());
    assert_eq!(preview.language.as_deref(), Some("English"));
    assert!(preview.publisher.is_some());
    assert_eq!(cover_size(&preview), (1000, 1500));
    let rows = preview.rows();
    assert_eq!(row(&rows, "Length"), Some("10 pages"));
}

#[test]
fn a_cb7_reads_as_a_comic() {
    let Some(preview) = preview("comics/night-train-to-kyoto-1.cb7") else {
        return;
    };
    assert_eq!(preview.format, "CB7");
    assert_eq!(preview.length, Some(Length::Pages(12)));
    assert_eq!(preview.language.as_deref(), Some("Japanese"));
    assert!(preview.cover.is_some());
}

#[test]
fn a_comic_without_metadata_takes_its_title_from_the_file_name() {
    let Some(preview) = preview("comics/harbour-sketches.cbt") else {
        return;
    };
    assert_eq!(preview.title, "harbour-sketches");
    assert!(preview.authors.is_empty());
    assert_eq!(preview.format, "CBT");
    assert_eq!(preview.length, Some(Length::Pages(12)));
    let rows = preview.rows();
    let labels: Vec<_> = rows.iter().map(|(label, _)| *label).collect();
    assert_eq!(labels, ["Format", "Length"]);
}

#[test]
fn a_comic_with_a_broken_page_still_previews() {
    let Some(preview) = preview("comics/broken-page.cbz") else {
        return;
    };
    assert_eq!(preview.title, "Broken Page");
    assert_eq!(preview.length, Some(Length::Pages(5)));
}

#[test]
fn an_archive_without_pages_has_no_preview() {
    let Some(comic) = corpus("comics/no-pages.cbz") else {
        return;
    };
    assert!(matches!(read(&comic), Err(PreviewError::Unreadable(_))));
}

#[test]
fn a_pdf_stays_with_the_quick_look_of_the_system() {
    let Some(folder) = corpus("pdf") else {
        return;
    };
    let pdf = std::fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .find(|path| path.extension().is_some_and(|e| e == "pdf"))
        .expect("a PDF of the corpus");
    assert!(matches!(read(&pdf), Err(PreviewError::NotCovered)));
}

#[test]
fn a_plain_palm_book_has_first_lines_without_a_cover() {
    let Some(preview) = preview("palmdoc/jungle-book-ia250palm.pdb") else {
        return;
    };
    assert_eq!(preview.format, "PDB");
    assert!(preview.cover.is_none());
    assert!(preview.first_lines.is_some());
}

fn files(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            files(&path, out);
        } else {
            out.push(path);
        }
    }
}

#[test]
fn the_header_gives_the_size_of_each_cover_of_the_corpus() {
    let Some(corpus) = ryn_test_rules::private::file("corpus") else {
        return;
    };
    let mut paths = Vec::new();
    files(&corpus, &mut paths);
    let mut covers = 0;
    for path in paths {
        let Some(format) = ryn_formats::detect_format(&path) else {
            continue;
        };
        if format == ryn_api::Format::Pdf {
            continue;
        }
        let Some(cover) = ryn_formats::read_metadata(&path, format)
            .ok()
            .and_then(|meta| meta.cover)
        else {
            continue;
        };
        let decoded = image::ImageReader::new(std::io::Cursor::new(&cover.bytes))
            .with_guessed_format()
            .ok()
            .and_then(|reader| reader.into_dimensions().ok());
        if let Some(size) = decoded {
            assert_eq!(
                ryn_formats::comic::image_size(&cover.bytes),
                Some(size),
                "{}",
                path.display()
            );
            covers += 1;
        }
    }
    assert!(covers > 20, "{covers} covers");
}

#[test]
fn a_book_of_short_lines_does_not_quote_the_licence_after_it() {
    for (name, quotes) in [
        ("pdf/london-town-pg21650.epub", true),
        ("pdf/lysistrati-pg17814.epub", false),
    ] {
        let Some(preview) = preview(name) else {
            return;
        };
        let lines = preview.first_lines;
        assert_eq!(lines.is_some(), quotes, "{name}: {lines:?}");
        assert!(
            !lines.as_deref().unwrap_or_default().contains("refund"),
            "{name}: {lines:?}"
        );
    }
}
