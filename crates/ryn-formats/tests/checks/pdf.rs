use crate::common::builders::handmade_pdf;
use crate::common::{full_spec, long_spec, write_temp};
use ryn_api::Format;
use ryn_fixtures::books::{BookSpec, pdf};
use ryn_fixtures::locked_pdf::{self, Cipher, Lock};
use ryn_fixtures::protection::pdf_with_encryption;
use ryn_formats::pdf::read_metadata_bytes;
use ryn_formats::{FormatError, Protection, extract_text, protection, read_metadata, word_count};

#[test]
fn reads_pdf_info_metadata() {
    let spec = full_spec();
    let (_dir, path) = write_temp("book.pdf", &pdf(&spec));
    let meta = read_metadata(&path, Format::Pdf).unwrap();
    assert_eq!(meta.title.as_deref(), Some("The Left Hand of Darkness"));
    assert_eq!(meta.authors, vec!["Ursula K. Le Guin", "Second Author"]);
    assert_eq!(meta.subjects, vec!["Science Fiction", "Classics"]);
    assert_eq!(meta.pubdate, None);
    assert!(meta.languages.is_empty());
    assert!(meta.identifiers.is_empty());
    assert_eq!(meta.description, None);
    assert_eq!(meta.publisher, None);
    assert_eq!(meta.series, None);
    assert_eq!(meta.cover, None);
}

#[test]
fn the_author_field_of_a_pdf_can_give_one_author_with_a_comma() {
    for (field, author) in [
        ("Austen, Jane", "Jane Austen"),
        ("Merriam-Webster, Inc.", "Merriam-Webster, Inc."),
        ("Jane Doe, MBA", "Jane Doe, MBA"),
    ] {
        let spec = BookSpec::new("A Book", field);
        let (_dir, path) = write_temp("book.pdf", &pdf(&spec));
        let meta = read_metadata(&path, Format::Pdf).unwrap();
        assert_eq!(meta.authors, [author], "{field}");
    }
}

#[test]
fn reads_utf16_pdf_metadata() {
    let mut spec = BookSpec::new("அறம்", "ஜெயமோகன்");
    spec.chapters = vec![vec!["ASCII text only.".to_owned()]];
    let (_dir, path) = write_temp("book.pdf", &pdf(&spec));
    let meta = read_metadata(&path, Format::Pdf).unwrap();
    assert_eq!(meta.title.as_deref(), Some("அறம்"));
    assert_eq!(meta.authors, vec!["ஜெயமோகன்"]);
    assert_eq!(
        extract_text(&path, Format::Pdf).unwrap(),
        "ASCII text only."
    );
}

#[test]
fn extracts_pdf_text_in_page_order() {
    let (_dir, path) = write_temp("book.pdf", &pdf(&full_spec()));
    assert_eq!(
        extract_text(&path, Format::Pdf).unwrap(),
        "Winter is a world.\nGenly Ai arrives.\nThe king is pregnant."
    );
}

#[test]
fn pdf_word_count_matches_the_spec() {
    let spec = long_spec();
    let (_dir, path) = write_temp("book.pdf", &pdf(&spec));
    assert_eq!(word_count(&path, Format::Pdf).unwrap(), spec.word_count());
}

#[test]
fn reads_handmade_pdf_metadata() {
    let (_dir, path) = write_temp("book.pdf", &handmade_pdf());
    let meta = read_metadata(&path, Format::Pdf).unwrap();
    assert_eq!(meta.title.as_deref(), Some("Café (draft)"));
    assert_eq!(meta.authors, vec!["Ann Smith", "Bob Jones", "Cy"]);
    assert_eq!(meta.description.as_deref(), Some("A short description."));
    assert_eq!(meta.subjects, vec!["alpha", "beta", "gamma"]);
    assert_eq!(meta.pubdate, None);
    assert_eq!(meta.languages, vec!["ta"]);
}

#[test]
fn extracts_handmade_pdf_text() {
    let (_dir, path) = write_temp("book.pdf", &handmade_pdf());
    assert_eq!(
        extract_text(&path, Format::Pdf).unwrap(),
        "Hello world\nSecond\nline\nஅஆஇ அ"
    );
}

fn locks() -> Vec<Lock<'static>> {
    let mut locks = Vec::new();
    for cipher in Cipher::ALL {
        for (plain_metadata, plain_content, object_stream) in [
            (false, false, false),
            (true, false, false),
            (false, true, false),
            (true, true, true),
        ] {
            let has_filters = !matches!(cipher, Cipher::Rc4Revision2 | Cipher::Rc4Revision3);
            if has_filters || !(plain_metadata || plain_content) {
                locks.push(Lock {
                    plain_metadata,
                    plain_content,
                    object_stream,
                    ..Lock::new(cipher)
                });
            }
        }
    }
    locks
}

#[test]
fn a_pdf_that_only_forbids_printing_and_copying_reads_as_any_other() {
    for lock in locks() {
        let bytes = locked_pdf::pdf("The tide came in at noon.", &lock);
        let (_dir, path) = write_temp("book.pdf", &bytes);
        let meta = read_metadata(&path, Format::Pdf).unwrap_or_else(|e| panic!("{lock:?}: {e}"));
        assert_eq!(meta.title.as_deref(), Some("Locked Notes"), "{lock:?}");
        assert_eq!(meta.authors, ["A. Writer"], "{lock:?}");
        assert_eq!(meta.languages, ["en"], "{lock:?}");
        assert_eq!(
            extract_text(&path, Format::Pdf).unwrap(),
            "The tide came in at noon.",
            "{lock:?}"
        );
    }
}

#[test]
fn a_pdf_of_version_4_without_a_key_length_reads() {
    let lock = Lock::new(Cipher::Aes128);
    let bytes = locked_pdf::pdf("The tide came in at noon.", &lock);
    let bytes = replaced(&bytes, b" /Length 128", b"");
    let meta = read_metadata_bytes(&bytes).unwrap();
    assert_eq!(meta.title.as_deref(), Some("Locked Notes"));
}

#[test]
fn a_pdf_that_needs_a_password_says_so() {
    for cipher in Cipher::ALL {
        let lock = Lock {
            user_password: "sesame",
            ..Lock::new(cipher)
        };
        let bytes = locked_pdf::pdf("The tide came in at noon.", &lock);
        let (_dir, path) = write_temp("book.pdf", &bytes);
        let protection = protection(&path, Format::Pdf).unwrap();
        assert_eq!(protection, Some(Protection::Password), "{cipher:?}");
        assert!(matches!(
            read_metadata(&path, Format::Pdf),
            Err(FormatError::Unsupported(_))
        ));
    }
}

#[test]
fn a_pdf_whose_check_value_does_not_fit_the_empty_password_does_not_open() {
    for cipher in Cipher::ALL {
        let mut bytes = locked_pdf::pdf("The tide came in at noon.", &Lock::new(cipher));
        let at = bytes.windows(4).position(|w| w == b"/U <").unwrap() + 4;
        bytes[at] = if bytes[at] == b'0' { b'1' } else { b'0' };
        let (_dir, path) = write_temp("book.pdf", &bytes);
        let protection = protection(&path, Format::Pdf).unwrap();
        assert_eq!(protection, Some(Protection::Password), "{cipher:?}");
    }
}

#[test]
fn a_pdf_with_a_handler_or_a_method_that_is_not_of_the_specification_has_copy_protection() {
    let plain = pdf(&BookSpec::new("Notes", "A. Writer"));
    let shop = ryn_fixtures::protection::pdf(plain.clone());
    let version = pdf_with_encryption(plain, "<< /Filter /Standard /V 9 /R 9 >>");
    let locked = locked_pdf::pdf("The tide.", &Lock::new(Cipher::Aes256Revision6));
    let method = replaced(&locked, b"/CFM /AESV3", b"/CFM /AESV9");
    for bytes in [shop, version, method] {
        let (_dir, path) = write_temp("book.pdf", &bytes);
        let protection = protection(&path, Format::Pdf).unwrap();
        assert_eq!(protection, Some(Protection::Drm));
    }
}

#[test]
fn sec_a_damaged_encrypt_dictionary_is_an_error_and_no_panic() {
    let plain = pdf(&BookSpec::new("Notes", "A. Writer"));
    for dictionary in [
        "99 0 R",
        "[]",
        "<< >>",
        "<< /Filter /Standard >>",
        "<< /Filter /Standard /V 1 /R 2 /O (x) /U (y) /P -4 >>",
        "<< /Filter /Standard /V 5 /R 6 /U () /UE () >>",
        "<< /Filter /Standard /V 2 /R 3 /Length -9223372036854775808 /O 1 0 R /U 1 0 R /P 1e99 >>",
    ] {
        let bytes = pdf_with_encryption(plain.clone(), dictionary);
        assert!(
            matches!(read_metadata_bytes(&bytes), Err(FormatError::Malformed(_))),
            "{dictionary}"
        );
    }
    let mut panics = Vec::new();
    for cipher in [
        Cipher::Rc4Revision3,
        Cipher::Aes128,
        Cipher::Aes256Revision5,
    ] {
        let lock = Lock {
            object_stream: true,
            ..Lock::new(cipher)
        };
        let bytes = locked_pdf::pdf("The tide came in at noon.", &lock);
        let start = bytes.windows(7).position(|w| w == b"8 0 obj").unwrap();
        let end = start
            + bytes[start..]
                .windows(6)
                .position(|w| w == b"endobj")
                .unwrap();
        let hex = |byte: u8| byte.is_ascii_hexdigit();
        let places = (start..end).filter(|&at| !(hex(bytes[at - 1]) && hex(bytes[at])));
        for (at, byte) in places.zip([b'9', b'>', 0xFF].into_iter().cycle()) {
            let mut damaged = bytes.clone();
            damaged[at] = byte;
            if std::panic::catch_unwind(|| read_metadata_bytes(&damaged)).is_err() {
                panics.push(format!(
                    "{cipher:?}: the byte {byte:#04x} at {}",
                    at - start
                ));
            }
        }
    }
    assert!(panics.is_empty(), "{panics:#?}");
}

fn replaced(bytes: &[u8], from: &[u8], to: &[u8]) -> Vec<u8> {
    let at = bytes.windows(from.len()).position(|w| w == from).unwrap();
    [&bytes[..at], to, &bytes[at + from.len()..]].concat()
}

#[test]
fn a_pdf_without_objects_is_malformed() {
    let (_dir, path) = write_temp("book.pdf", b"%PDF-1.4\nnothing here\n%%EOF\n");
    assert!(matches!(
        read_metadata(&path, Format::Pdf),
        Err(FormatError::Malformed(_))
    ));
    assert!(matches!(
        extract_text(&path, Format::Pdf),
        Err(FormatError::Malformed(_))
    ));
}
