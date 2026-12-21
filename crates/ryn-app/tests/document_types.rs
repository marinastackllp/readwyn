//! The system opens each book format with the app: the document types of `macos/Info.plist`
//! and the MIME types of the desktop entry cover every extension that the app reads
//! (`docs/reading/reader.md`, "A book file from the desktop").

use ryn_api::Format;

const PLIST: &str = include_str!("../../../macos/Info.plist");
const PREVIEW_PLIST: &str = include_str!("../../../macos/preview/Info.plist");
const DESKTOP: &str = include_str!("../../../linux/app/com.readwyn.Readwyn.desktop");
const MIME: &str = include_str!("../../../linux/app/com.readwyn.Readwyn.xml");

/// The extensions of the files that a user opens as books. `.zip` is no claim of the app:
/// every ZIP file would then open in Readwyn.
const EXTENSIONS: [&str; 11] = [
    "epub", "mobi", "azw", "azw3", "prc", "pdb", "pdf", "oeb", "cbz", "cb7", "cbt",
];

fn dict_with(needle: &str) -> &'static str {
    let at = PLIST.find(needle).unwrap_or_else(|| panic!("{needle}"));
    let start = PLIST[..at].rfind("<dict>").unwrap();
    let end = at + PLIST[at..].find("</dict>").unwrap();
    &PLIST[start..end]
}

#[test]
fn the_app_claims_every_extension_that_it_reads_and_no_zip_file() {
    for extension in EXTENSIONS {
        assert!(Format::from_extension(extension).is_some(), "{extension}");
        let tag = format!("<string>{extension}</string>");
        assert!(
            PLIST.contains(&tag) || extension == "pdf",
            "macos/Info.plist: {extension}"
        );
        assert!(
            MIME.contains(&format!("*.{extension}")) || ["epub", "pdf"].contains(&extension),
            "the MIME package: {extension}"
        );
    }
    assert!(!PLIST.contains("<string>zip</string>"));
    assert!(!MIME.contains("*.zip"));
}

/// `docs/reading/reader.md`, "Quick Look": the extension previews each imported type, and PDF stays
/// with the system.
#[test]
fn the_quick_look_extension_covers_each_imported_type_and_no_pdf() {
    for part in PLIST.split("<key>UTTypeIdentifier</key>").skip(1) {
        let identifier = part
            .split("<string>")
            .nth(1)
            .and_then(|s| s.split("</string>").next())
            .unwrap();
        assert!(
            PREVIEW_PLIST.contains(&format!("<string>{identifier}</string>")),
            "{identifier}"
        );
    }
    assert!(!PREVIEW_PLIST.contains("com.adobe.pdf"));
}

#[test]
fn each_imported_type_has_a_document_type_and_the_app_only_views() {
    let imported = PLIST.split("<key>UTTypeIdentifier</key>").skip(1);
    for part in imported {
        let identifier = part
            .split("<string>")
            .nth(1)
            .and_then(|s| s.split("</string>").next())
            .unwrap();
        let claim = format!("<array>\n\t\t\t\t<string>{identifier}</string>");
        assert!(PLIST.contains(&claim), "{identifier}");
    }
    assert_eq!(
        PLIST.matches("<key>CFBundleTypeRole</key>").count(),
        PLIST.matches("<string>Viewer</string>").count()
    );
}

#[test]
fn preview_keeps_pdf() {
    let pdf = dict_with("<string>com.adobe.pdf</string>");
    assert!(pdf.contains("<string>Alternate</string>"), "{pdf}");
    assert!(!pdf.contains("<string>Default</string>"), "{pdf}");
}

#[test]
fn the_desktop_entry_passes_files_and_lists_each_type() {
    assert!(DESKTOP.contains("\nExec=readwyn %U\n"));
    let line = DESKTOP
        .lines()
        .find_map(|l| l.strip_prefix("MimeType="))
        .unwrap();
    let types: Vec<&str> = line.split(';').filter(|t| !t.is_empty()).collect();
    assert!(types.contains(&"x-scheme-handler/readwyn"));
    assert!(types.contains(&"application/epub+zip"));
    assert!(types.contains(&"application/pdf"));
    for part in MIME.split("<mime-type type=\"").skip(1) {
        let name = part.split('"').next().unwrap();
        assert!(types.contains(&name), "{name}");
    }
}
