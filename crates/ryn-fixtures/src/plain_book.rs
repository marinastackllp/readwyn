//! An EPUB file of exactly the given files.

use std::io::{Cursor, Write};

const NAV: &str = "nav.xhtml";

fn item(name: &str) -> String {
    let extension = name.rsplit('.').next().unwrap_or_default();
    let media_type = match extension {
        "xhtml" => "application/xhtml+xml",
        "css" => "text/css",
        "svg" => "image/svg+xml",
        "jpg" => "image/jpeg",
        "ncx" => "application/x-dtbncx+xml",
        other => &format!("image/{other}"),
    };
    let nav = if name == NAV {
        " properties=\"nav\""
    } else {
        ""
    };
    format!("<item id=\"{name}\" href=\"{name}\" media-type=\"{media_type}\"{nav}/>")
}

/// `chapters` can name a file that the book does not hold, and can name one file many times.
pub fn package<'a>(
    files: impl IntoIterator<Item = &'a str>,
    chapters: impl IntoIterator<Item = &'a str>,
) -> String {
    let manifest: String = files.into_iter().map(item).collect();
    let spine: String = chapters
        .into_iter()
        .map(|name| format!("<itemref idref=\"{name}\"/>"))
        .collect();
    format!(
        "<package version=\"3.0\"><manifest>{manifest}</manifest><spine>{spine}</spine></package>"
    )
}

/// The files keep their order in the ZIP file and are not compressed. Each `.xhtml` file is a
/// chapter, except `nav.xhtml`, which is the table of contents. A file `c.opf` replaces the
/// package that this function writes.
pub fn epub<N: AsRef<str>, C: AsRef<[u8]>>(files: &[(N, C)]) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options = crate::zip_options().compression_method(zip::CompressionMethod::Stored);
    let mut add = |name: &str, content: &[u8]| {
        zip.start_file(name, options).unwrap();
        zip.write_all(content).unwrap();
    };
    add(
        "META-INF/container.xml",
        b"<container><rootfiles><rootfile full-path=\"c.opf\" \
          media-type=\"application/oebps-package+xml\"/></rootfiles></container>",
    );
    let names = || files.iter().map(|(name, _)| name.as_ref());
    for (name, content) in files {
        add(name.as_ref(), content.as_ref());
    }
    if !names().any(|name| name == "c.opf") {
        let chapters = names().filter(|name| name.ends_with(".xhtml") && *name != NAV);
        add("c.opf", package(names(), chapters).as_bytes());
    }
    zip.finish().unwrap().into_inner()
}
