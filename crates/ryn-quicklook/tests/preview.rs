//! The entry point of the Quick Look extension over real files of `corpus/`, in the private
//! files (`docs/reading/reader.md`, "Quick Look").

use std::path::{Path, PathBuf};
use std::time::Duration;

use ryn_quicklook::{Length, Preview, PreviewError, read, read_within};

/// The file or the folder `name` of the corpus, in the private files
/// (`ryn_test_rules::private`). `None` after a skip if the private files are absent: the
/// caller returns.
fn corpus(name: &str) -> Option<PathBuf> {
    ryn_test_rules::private::file(&format!("corpus/{name}"))
}

/// The preview of a book of the corpus, with all the time that it needs: these tests check
/// what the preview shows. [`ryn_quicklook::TIME_LIMIT`] holds on the clock, and a debug
/// build on a busy server can pass it: the Tamil EPUB took 5 s in a gate and came without
/// its first lines. The tests of `limit` check the time limit. `None` after a skip
/// ([`corpus`]).
fn preview(name: &str) -> Option<Preview> {
    let preview = read_within(&corpus(name)?, Duration::from_secs(120))
        .unwrap_or_else(|error| panic!("{name}: {error}"));
    Some(preview)
}

/// The dimensions of a cover: proof that its bytes are an image.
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

#[test]
fn an_epub_gives_each_detail_of_the_board() {
    let name = "source-epubs/leaves-of-grass-pg1322.epub";
    let (Some(file), Some(preview)) = (corpus(name), preview(name)) else {
        return;
    };
    assert_eq!(preview.title, "Leaves of Grass");
    assert_eq!(preview.authors, ["Walt Whitman"]);
    assert_eq!(preview.format, "EPUB");
    assert_eq!(preview.size, std::fs::metadata(file).unwrap().len());
    let Some(Length::Words(words)) = preview.length else {
        panic!("{:?}", preview.length);
    };
    assert!((100_000..200_000).contains(&words), "{words}");
    assert_eq!(preview.language.as_deref(), Some("English"));
    assert!(preview.publisher.is_none());
    let (width, height) = cover_size(&preview);
    assert!(height > width, "{width} x {height}");
    let lines = preview.first_lines.as_deref().expect("first lines");
    assert!(!lines.contains("Gutenberg"), "{lines}");
    assert!(lines.chars().count() > 100, "{lines}");
}

#[test]
fn the_rows_follow_the_board_and_leave_out_what_the_file_does_not_say() {
    let Some(preview) = preview("source-epubs/leaves-of-grass-pg1322.epub") else {
        return;
    };
    let rows = preview.rows();
    let labels: Vec<_> = rows.iter().map(|(label, _)| *label).collect();
    assert_eq!(labels, ["Format", "Length", "Language"]);
    assert_eq!(row(&rows, "Language"), Some("English"));
    let format = row(&rows, "Format").unwrap();
    assert!(
        format.starts_with("EPUB · ") && format.ends_with(" MB"),
        "{format}"
    );
    let length = row(&rows, "Length").unwrap();
    assert!(
        length.starts_with("About ") && length.ends_with(",000 words"),
        "{length}"
    );
}

#[test]
fn a_tamil_epub_names_its_language_and_its_publisher() {
    let Some(preview) = preview("source-epubs/ponniyin-selvan-iaponniyinselvan202209.epub") else {
        return;
    };
    assert_eq!(preview.title, "பொன்னியின் செல்வன்");
    assert_eq!(preview.language.as_deref(), Some("Tamil"));
    assert_eq!(preview.publisher.as_deref(), Some("FreeTamilEbooks.com"));
    let lines = preview.first_lines.as_deref().expect("first lines");
    assert!(
        lines
            .chars()
            .any(|c| ('\u{0B80}'..='\u{0BFF}').contains(&c)),
        "{lines}"
    );
}

#[test]
fn a_mobi_gives_its_details() {
    let Some(preview) = preview("mobi6/crime-and-punishment-pg2554.mobi") else {
        return;
    };
    assert_eq!(preview.title, "Crime and Punishment");
    assert_eq!(preview.authors, ["Fyodor Dostoyevsky"]);
    assert_eq!(preview.format, "MOBI");
    assert!(
        matches!(preview.length, Some(Length::Words(n)) if n > 150_000),
        "{:?}",
        preview.length
    );
    assert_eq!(preview.language.as_deref(), Some("English"));
    assert!(preview.first_lines.is_some());
}

#[test]
fn an_azw3_says_azw3_and_gives_its_details() {
    let Some(preview) = preview("azw3/dracula-pg345.azw3") else {
        return;
    };
    assert_eq!(preview.title, "Dracula");
    assert_eq!(preview.authors, ["Bram Stoker"]);
    assert_eq!(preview.format, "AZW3");
    assert!(
        matches!(preview.length, Some(Length::Words(n)) if n > 100_000),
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
    let Some(preview) = preview("palmdoc/ivanhoe-ia250palm.pdb") else {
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

/// The extension reads the size of a cover from its header. For each cover of `corpus/`
/// that the `image` crate reads, the header gives the same size.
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
