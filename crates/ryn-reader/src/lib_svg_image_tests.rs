//! An SVG image of a chapter goes into the image folder of the book only under the name
//! of an SVG file and if it passes the check of an SVG image (`docs/security.md`): the
//! window draws it with resvg, which recurses into nested elements and reads each file
//! that the image names.

use super::*;

use std::io::Write;

/// Writes an EPUB of one chapter, `c0.xhtml`, that shows the image `name` with the bytes
/// `image`, into `dir`.
fn book_with_image(dir: &Path, name: &str, media_type: &str, image: &[u8]) -> PathBuf {
    let path = dir.join("book.epub");
    let mut zip = zip::ZipWriter::new(fs::File::create(&path).unwrap());
    let options = zip::write::SimpleFileOptions::default();
    let package = format!(
        "<package version=\"3.0\"><manifest>\
         <item id=\"c0\" href=\"c0.xhtml\" media-type=\"application/xhtml+xml\"/>\
         <item id=\"pic\" href=\"{name}\" media-type=\"{media_type}\"/>\
         </manifest><spine><itemref idref=\"c0\"/></spine></package>"
    );
    let chapter =
        format!("<html><body><p>Before<img src=\"{name}\" alt=\"p\"/>After</p></body></html>");
    let entries: [(&str, &[u8]); 4] = [
        (
            "META-INF/container.xml",
            b"<container><rootfiles><rootfile full-path=\"c.opf\" \
              media-type=\"application/oebps-package+xml\"/></rootfiles></container>",
        ),
        ("c.opf", package.as_bytes()),
        ("c0.xhtml", chapter.as_bytes()),
        (name, image),
    ];
    for (entry, content) in entries {
        zip.start_file(entry, options).unwrap();
        zip.write_all(content).unwrap();
    }
    zip.finish().unwrap();
    path
}

/// Whether the chapter shows the image, and whether the image folder of the book holds a
/// file afterwards.
fn shown(name: &str, media_type: &str, image: &[u8]) -> (bool, bool) {
    let dir = tempfile::tempdir().unwrap();
    let book = book_with_image(dir.path(), name, media_type, image);
    let images = dir.path().join("img");
    let doc = ReaderDoc::open(&book, &images).unwrap();
    let budget = Cell::new(MAX_CHAPTER_IMAGE_BYTES);
    let info = doc.image("c0.xhtml", name, &budget);
    let folder_has_files = fs::read_dir(&images).map_or(0, |e| e.count()) > 0;
    (info.is_some(), folder_has_files)
}

fn svg(body: &str) -> Vec<u8> {
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" \
         xmlns:xlink=\"http://www.w3.org/1999/xlink\" width=\"400\" height=\"300\">{body}</svg>"
    )
    .into_bytes()
}

#[test]
fn a_plain_svg_image_shows() {
    let (info, folder) = shown(
        "fig.svg",
        "image/svg+xml",
        &svg("<rect width=\"400\" height=\"300\" fill=\"#4a6\"/>"),
    );
    assert!(info);
    assert!(folder);
}

#[test]
fn sec_svg_100000_nested_groups_do_not_show() {
    let depth = 100_000;
    let body = format!(
        "{}<rect width=\"10\" height=\"10\"/>{}",
        "<g>".repeat(depth),
        "</g>".repeat(depth)
    );
    let (info, folder) = shown("deep.svg", "image/svg+xml", &svg(&body));
    assert!(!info);
    assert!(!folder);
}

#[test]
fn sec_svg_noise_of_a_billion_octaves_does_not_show() {
    let noise = b"<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"4096\" height=\"4096\" \
        viewBox=\"0 0 4096 4096\">\
        <filter id=\"f\" x=\"0\" y=\"0\" width=\"1\" height=\"1\" filterUnits=\"objectBoundingBox\">\
        <feTurbulence type=\"fractalNoise\" baseFrequency=\"0.01\" numOctaves=\"1000000000\" seed=\"7\"/>\
        <feGaussianBlur stdDeviation=\"100000\"/></filter>\
        <rect width=\"4096\" height=\"4096\" filter=\"url(#f)\"/></svg>";
    let (info, folder) = shown("noise.svg", "image/svg+xml", noise);
    assert!(!info);
    assert!(!folder);
}

#[test]
fn sec_svg_that_names_local_files_does_not_show() {
    let body = "<image xlink:href=\"file:///etc/passwd\" width=\"100\" height=\"100\"/>\
        <image href=\"/dev/zero\" x=\"100\" y=\"100\" width=\"100\" height=\"100\"/>\
        <image href=\"../../../../../../../../../../root/.ssh/id_rsa\" width=\"100\" height=\"100\"/>\
        <rect y=\"200\" width=\"400\" height=\"100\" fill=\"#4a6\"/>";
    let (info, folder) = shown("peek.svg", "image/svg+xml", &svg(body));
    assert!(!info);
    assert!(!folder);
}

#[test]
fn sec_svg_named_jpeg_does_not_show() {
    // A small SVG image: only its name refuses it.
    let image = svg("<rect width=\"400\" height=\"300\" fill=\"#795\"/>");
    let (info, folder) = shown("photo.jpg", "image/jpeg", &image);
    assert!(!info);
    assert!(!folder);
    // A large SVG image: 8000 x 8000 units.
    let large = b"<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"8000\" height=\"8000\" \
        viewBox=\"0 0 8000 8000\"><rect width=\"8000\" height=\"8000\" fill=\"#795\"/></svg>";
    let (info, _) = shown("photo.jpg", "image/jpeg", large);
    assert!(!info);
    // Under the name of an SVG file, it shows as a smaller copy within the pixel limit.
    let (info, _) = shown("photo.svg", "image/svg+xml", large);
    assert!(info);
}

#[test]
fn an_svg_image_has_its_size_and_a_formula_too_large_shows_as_a_smaller_copy() {
    let dir = tempfile::tempdir().unwrap();
    let plain = svg("<rect width=\"400\" height=\"300\" fill=\"#4a6\"/>");
    let book = book_with_image(dir.path(), "fig.svg", "image/svg+xml", &plain);
    let doc = ReaderDoc::open(&book, &dir.path().join("img")).unwrap();
    let budget = Cell::new(MAX_CHAPTER_IMAGE_BYTES);
    let info = doc.image("c0.xhtml", "fig.svg", &budget).unwrap();
    assert_eq!((info.width, info.height), (Some(400), Some(300)));

    // A formula of MathJax: 15,000 x 3,000 units given as pixels.
    let formula = b"<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"15000px\" \
                    height=\"3000px\" viewBox=\"0 -750 15000 3000\">\
                    <path d=\"M0 0H15000V2250H0Z\"/></svg>";
    let dir = tempfile::tempdir().unwrap();
    let book = book_with_image(dir.path(), "eq.svg", "image/svg+xml", formula);
    let doc = ReaderDoc::open(&book, &dir.path().join("img")).unwrap();
    let budget = Cell::new(MAX_CHAPTER_IMAGE_BYTES);
    let info = doc.image("c0.xhtml", "eq.svg", &budget).unwrap();
    let (width, height) = (info.width.unwrap(), info.height.unwrap());
    assert!(
        (width as f32 / height as f32 - 5.0).abs() < 0.05,
        "{width} x {height}"
    );
    let scale = f64::from(ryn_formats::svg::SVG_SCALE);
    let pixels = f64::from(width) * f64::from(height) * scale * scale;
    assert!(pixels <= ryn_formats::MAX_COVER_PIXELS as f64);
    // The file in the image folder is the smaller copy, which the check passes.
    let copy = fs::read(&info.path).unwrap();
    assert!(ryn_formats::svg::check_svg(&copy, ryn_formats::MAX_COVER_PIXELS).is_ok());
}
