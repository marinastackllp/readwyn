//! The memory of a merge (`docs/security.md`, the rules of the merge and the split): the
//! merge moves each file of a source book into the merged book, so it holds one copy of a
//! large image, not two. A cover of 23 MB took more than 128 MiB in a merge that copied
//! each file of the books.
//!
//! The test binary counts the bytes that it allocates (`Counting`), so it holds this one
//! test only: another test that runs at the same time would count too.

use std::alloc::{GlobalAlloc, Layout, System};
use std::io::{Read, Write};
use std::sync::atomic::{AtomicUsize, Ordering};

use ryn_convert::omnibus::{MergeBook, MergeOptions, merge};

/// The global allocator of this binary: the system allocator, and the bytes that are
/// allocated now and at most.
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

/// The size of the image of the first book: a PNG signature, then zeros.
const IMAGE: usize = 24 << 20;

/// An EPUB 2 with one document and, if `image` is given, one PNG image `big.png` that the
/// document shows.
fn epub(title: &str, image: Option<&[u8]>) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let deflated = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    zip.start_file("mimetype", stored).unwrap();
    zip.write_all(b"application/epub+zip").unwrap();
    zip.start_file("META-INF/container.xml", deflated).unwrap();
    zip.write_all(
        br#"<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#,
    )
    .unwrap();
    let picture = if image.is_some() {
        "<img src=\"big.png\" alt=\"\"/>"
    } else {
        ""
    };
    zip.start_file("OEBPS/text.xhtml", deflated).unwrap();
    write!(
        zip,
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<html xmlns=\"http://www.w3.org/1999/xhtml\"><head><title>{title}</title></head><body><p>The text of {title}.</p>{picture}</body></html>\n"
    )
    .unwrap();
    let mut manifest = String::from(
        "<item id=\"text\" href=\"text.xhtml\" media-type=\"application/xhtml+xml\"/>",
    );
    if let Some(image) = image {
        zip.start_file("OEBPS/big.png", deflated).unwrap();
        zip.write_all(image).unwrap();
        manifest.push_str("<item id=\"big\" href=\"big.png\" media-type=\"image/png\"/>");
    }
    zip.start_file("OEBPS/content.opf", deflated).unwrap();
    write!(
        zip,
        "<?xml version=\"1.0\" encoding=\"utf-8\"?><package xmlns=\"http://www.idpf.org/2007/opf\" version=\"2.0\" unique-identifier=\"id\"><metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\"><dc:identifier id=\"id\">urn:uuid:5a0c3a8e-0f6b-4c1e-9d2a-7b4e8f1c2d3{}</dc:identifier><dc:title>{title}</dc:title><dc:language>en</dc:language></metadata><manifest>{manifest}</manifest><spine><itemref idref=\"text\"/></spine></package>",
        title.len() % 10
    )
    .unwrap();
    zip.finish().unwrap().into_inner()
}

#[test]
fn a_merge_holds_one_copy_of_a_large_image() {
    let mut image = vec![0u8; IMAGE];
    image[..8].copy_from_slice(b"\x89PNG\r\n\x1a\n");
    let books = [
        MergeBook {
            epub: epub("First", Some(&image)),
            title: "First".to_owned(),
            cover: None,
        },
        MergeBook {
            epub: epub("Second", None),
            title: "Second".to_owned(),
            cover: None,
        },
    ];
    drop(image);

    let start = LIVE.load(Ordering::SeqCst);
    PEAK.store(start, Ordering::SeqCst);
    let merged = merge(&books, &MergeOptions::default()).unwrap();
    let grown = PEAK.load(Ordering::SeqCst).saturating_sub(start);

    // The merged book holds the image whole.
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(merged)).unwrap();
    let name = (0..archive.len())
        .map(|i| archive.by_index(i).unwrap().name().to_owned())
        .find(|n| n.ends_with("big.png"))
        .unwrap();
    let mut bytes = Vec::new();
    archive
        .by_name(&name)
        .unwrap()
        .read_to_end(&mut bytes)
        .unwrap();
    assert_eq!(bytes.len(), IMAGE);
    assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n"));
    assert!(bytes[8..].iter().all(|b| *b == 0));
    // The memory: the decompressed image of the source, moved into the merged book, and the
    // image in the merged archive (a PNG is stored). A third copy, in the merge or in the
    // writer of the archive, adds another `IMAGE` bytes.
    assert!(
        grown < 3 * IMAGE,
        "the merge took {grown} bytes for an image of {IMAGE} bytes"
    );
}
