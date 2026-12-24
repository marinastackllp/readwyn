use std::alloc::{GlobalAlloc, Layout, System};
use std::io::{Read, Write};
use std::sync::atomic::{AtomicUsize, Ordering};

use ryn_convert::omnibus::{
    MergeBook, MergeOptions, NewBook, SplitOptions, SplitPart, merge, outline, split,
};

struct Counting;

static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

fn grew(size: usize) {
    let now = LIVE.fetch_add(size, Ordering::SeqCst) + size;
    PEAK.fetch_max(now, Ordering::SeqCst);
}

// SAFETY: each call goes to `System` with the same arguments; the counters do not change
// what the allocator returns.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: the caller keeps the contract of `GlobalAlloc::alloc`.
        let ptr = unsafe { System.alloc(layout) };
        if !ptr.is_null() {
            grew(layout.size());
        }
        ptr
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        // SAFETY: the caller keeps the contract of `GlobalAlloc::alloc_zeroed`.
        let ptr = unsafe { System.alloc_zeroed(layout) };
        if !ptr.is_null() {
            grew(layout.size());
        }
        ptr
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: the caller keeps the contract of `GlobalAlloc::dealloc`.
        unsafe { System.dealloc(ptr, layout) };
        LIVE.fetch_sub(layout.size(), Ordering::SeqCst);
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        // SAFETY: the caller keeps the contract of `GlobalAlloc::realloc`.
        let new = unsafe { System.realloc(ptr, layout, new_size) };
        if !new.is_null() {
            LIVE.fetch_sub(layout.size(), Ordering::SeqCst);
            grew(new_size);
        }
        new
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

fn nested(levels: usize, open: &str, close: &str, inside: &str) -> String {
    format!("{}{inside}{}", open.repeat(levels), close.repeat(levels))
}

#[derive(Default)]
struct Parts {
    folder: String,
    manifest: String,
    metadata: String,
    contents: String,
    narration: String,
    page: String,
    files: Vec<(String, String)>,
    new_paths: usize,
}

fn epub(parts: &Parts) -> Vec<u8> {
    let page = |body: &str| {
        format!(
            "<html xmlns=\"http://www.w3.org/1999/xhtml\"><head><title>Zoo</title></head><body>{body}</body></html>"
        )
    };
    let opf = format!(
        "<package xmlns=\"http://www.idpf.org/2007/opf\" version=\"3.0\" unique-identifier=\"id\"><metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\"><dc:identifier id=\"id\">zoo</dc:identifier><dc:title>Zoo</dc:title>{}<dc:language>en_US</dc:language><meta property=\"media:active-class\">spoken</meta></metadata><manifest><item id=\"nav\" href=\"nav.xhtml\" media-type=\"application/xhtml+xml\" properties=\"nav\"/><item id=\"cover\" href=\"cover.xhtml\" media-type=\"application/xhtml+xml\"/><item id=\"a\" href=\"a.xhtml\" media-type=\"application/xhtml+xml\" media-overlay=\"ov\"/><item id=\"ov\" href=\"a.smil\" media-type=\"application/smil+xml\"/><item id=\"p\" href=\"p\" media-type=\"image/png\"/>{}</manifest><spine><itemref idref=\"cover\"/><itemref idref=\"a\"/></spine></package>",
        parts.metadata, parts.manifest
    );
    let nav = page(&format!(
        "<nav epub:type=\"toc\"><ol><li><a href=\"a.xhtml\">One</a></li>{}</ol></nav>",
        parts.contents
    ));
    let smil = format!(
        "<smil xmlns=\"http://www.w3.org/ns/SMIL\" version=\"3.0\"><body>{}<par><text src=\"a.xhtml#p\"/><audio src=\"a.mp3\" clipBegin=\"0s\" clipEnd=\"2s\"/></par></body></smil>",
        parts.narration
    );
    let folder = &parts.folder;
    let container = format!(
        "<container version=\"1.0\" xmlns=\"urn:oasis:names:tc:opendocument:xmlns:container\"><rootfiles><rootfile full-path=\"{folder}content.opf\" media-type=\"application/oebps-package+xml\"/></rootfiles></container>"
    );
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    for (name, data) in [
        ("mimetype", "application/epub+zip"),
        ("META-INF/container.xml", container.as_str()),
        ("content.opf", opf.as_str()),
        ("nav.xhtml", nav.as_str()),
        ("a.smil", smil.as_str()),
        (
            "cover.xhtml",
            &page(&format!("<img src=\"cover.png\" alt=\"\"/>{}", parts.page)),
        ),
        (
            "a.xhtml",
            &page(&format!("<p id=\"p\">Zoo text.</p>{}", parts.page)),
        ),
        ("p", "\u{89}PNG"),
        ("b", "Zoo"),
    ] {
        let own = name == "mimetype" || name.starts_with("META-INF/");
        let folder = if own { "" } else { folder.as_str() };
        zip.start_file(format!("{folder}{name}"), options).unwrap();
        zip.write_all(data.as_bytes()).unwrap();
    }
    for (name, data) in &parts.files {
        zip.start_file(format!("{folder}{name}"), options).unwrap();
        zip.write_all(data.as_bytes()).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

fn peak<T>(run: impl FnOnce() -> T) -> (T, usize) {
    let start = LIVE.load(Ordering::SeqCst);
    PEAK.store(start, Ordering::SeqCst);
    let result = run();
    (result, PEAK.load(Ordering::SeqCst).saturating_sub(start))
}

#[test]
fn sec_a_long_value_of_a_book_is_not_copied_for_each_element_around_it() {
    const BOUND: usize = 52 << 20;
    const MANY_PAGES: usize = 20_000;
    let long = "x".repeat(1_000_000);
    let folder = || format!("{}/", "f".repeat(1_000));
    let books = [
        (
            "languages",
            Parts {
                metadata: nested(120, "<dc:language>", "</dc:language>", &long),
                ..Parts::default()
            },
        ),
        (
            "class names",
            Parts {
                metadata: nested(
                    120,
                    "<meta property=\"media:active-class\">",
                    "</meta>",
                    &long,
                ),
                ..Parts::default()
            },
        ),
        (
            "headings",
            Parts {
                contents: nested(
                    120,
                    "<li><span>Part</span><ol>",
                    "</ol></li>",
                    &format!("<li><a href=\"{long}.xhtml\">Two</a></li>"),
                ),
                ..Parts::default()
            },
        ),
        (
            "narrated parts",
            Parts {
                narration: nested(
                    120,
                    "<seq textref=\"cover.xhtml\">",
                    "</seq>",
                    &format!("<par><text src=\"{long}.xhtml#p\"/><audio src=\"a.mp3\"/></par>"),
                ),
                ..Parts::default()
            },
        ),
        (
            "many narrated parts",
            Parts {
                narration: nested(
                    15_000,
                    "<seq textref=\"cover.xhtml\">",
                    "</seq>",
                    &format!(
                        "<par><text src=\"{}.xhtml#p\"/><audio src=\"a.mp3\"/></par>",
                        "x".repeat(1_000)
                    ),
                ),
                ..Parts::default()
            },
        ),
        (
            "the folder of the contents",
            Parts {
                folder: folder(),
                contents: "<li><a href=\"#a\">Two</a></li>".repeat(15_000),
                ..Parts::default()
            },
        ),
        (
            "the folder of the package",
            Parts {
                folder: folder(),
                manifest: (0..20_000)
                    .map(|n| format!("<item id=\"i{n}\" href=\"b\"/>"))
                    .collect(),
                ..Parts::default()
            },
        ),
        (
            "a long ID of a file with many items",
            Parts {
                manifest: format!("<item id=\"{long}\" href=\"b\"/>")
                    + &(0..60)
                        .map(|n| format!("<item id=\"i{n}\" href=\"b\"/>"))
                        .collect::<String>(),
                ..Parts::default()
            },
        ),
        (
            "links of a page",
            Parts {
                folder: folder(),
                page: "<a href=\"b\"></a>".repeat(50_000),
                ..Parts::default()
            },
        ),
        (
            "a picture of both books",
            Parts {
                folder: folder(),
                page: "<img src=\"p\"/>".repeat(15_000),
                ..Parts::default()
            },
        ),
        (
            "a picture with two names in many pages",
            Parts {
                manifest: format!(
                    "<item id=\"long\" href=\"{}b\" media-type=\"image/png\"/><item id=\"b\" href=\"b\" media-type=\"image/png\"/>",
                    folder()
                ) + &(0..MANY_PAGES)
                    .map(|n| format!("<item id=\"i{n}\" href=\"{n}.xhtml\" media-type=\"application/xhtml+xml\"/>"))
                    .collect::<String>(),
                files: std::iter::once((format!("{}b", folder()), "Zoo".to_owned()))
                    .chain((0..MANY_PAGES).map(|n| {
                        let page = "<html><body><img src=\"b\"/><img src=\"b\"/><img src=\"b\"/><img src=\"b\"/></body></html>";
                        (format!("{n}.xhtml"), page.to_owned())
                    }))
                    .collect(),
                new_paths: 96 << 20,
                ..Parts::default()
            },
        ),
    ];
    let mut over = Vec::new();
    let mut lost = Vec::new();
    for (what, parts) in books {
        let epub = epub(&parts);
        let bound = BOUND + parts.new_paths;
        drop(parts);
        let (outline, outline_peak) = peak(|| outline(&epub).unwrap());
        assert_eq!(outline.entries.first().unwrap().label, "One", "{what}");
        drop(outline);
        let options = SplitOptions {
            parts: vec![SplitPart {
                entry: 0,
                book: NewBook {
                    title: "Zoo".to_owned(),
                    authors: Vec::new(),
                    series: None,
                    uid: "urn:uuid:zoo".to_owned(),
                },
            }],
        };
        let (_, split_peak) = peak(|| split(&epub, &options).unwrap());
        let books = [(); 2].map(|()| MergeBook {
            epub: epub.clone(),
            title: "Zoo".to_owned(),
            cover: None,
        });
        let (merged, merge_peak) = peak(|| merge(&books, &MergeOptions::default()).unwrap());
        let mut archive = zip::ZipArchive::new(std::io::Cursor::new(merged)).unwrap();
        let mut opf = String::new();
        let mut file = archive.by_name("content.opf").unwrap();
        file.read_to_string(&mut opf).unwrap();
        for kept in ["<dc:language>en_US<", ">spoken</meta>"] {
            if !opf.contains(kept) {
                lost.push((what, kept));
            }
        }
        for (step, peak) in [
            ("outline", outline_peak),
            ("split", split_peak),
            ("merge", merge_peak),
        ] {
            if peak >= bound {
                over.push((what, step, peak));
            }
        }
    }
    assert!(over.is_empty(), "over the bound: {over:?}");
    assert!(lost.is_empty(), "the new book has no {lost:?}");
}
