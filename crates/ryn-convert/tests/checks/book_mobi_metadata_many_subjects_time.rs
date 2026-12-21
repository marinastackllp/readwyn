//! The converter splits the EXTH subjects (and the authors and the languages) of a MOBI
//! book with a set of the parts, so a MOBI file with many subjects in one EXTH record
//! converts in linear time (`docs/security.md`).

use std::time::Duration;

use ryn_fixtures::books::{BookSpec, MobiCompression, mobi};

/// The subjects in the one EXTH 105 record. The record has about 3 MB. A linear split
/// takes well under a second; the quadratic split compares about 8 * 10^10 pairs.
const SUBJECTS: usize = 400_000;

/// The CPU time that the conversion may take (`ryn_test_rules::cpu`). A linear conversion
/// of this book takes some seconds, also in a debug build.
const TIME_LIMIT: Duration = Duration::from_secs(30);

#[test]
fn sec_many_exth_subjects_convert_in_linear_time() {
    let mut spec = BookSpec::new("Many Subjects", "An Author");
    let subjects: Vec<String> = (0..SUBJECTS).map(|i| format!("s{i}")).collect();
    // One EXTH 105 record: `ryn_formats` and the converter split it on `;`.
    spec.subjects = vec![subjects.join(";")];
    let file = mobi(&spec, MobiCompression::None);

    // Over the limit, the split of the parts searches the list of the parts for each part
    // (quadratic time).
    let result = ryn_test_rules::cpu::within(
        TIME_LIMIT,
        "the conversion of a MOBI book whose EXTH record holds many subjects",
        move || ryn_convert::convert(&file).map(|conversion| conversion.epub.len()),
    );
    match result {
        Ok(size) => assert!(size > 0, "the converted EPUB 3 is empty"),
        Err(error) => panic!("the MOBI book does not convert: {error}"),
    }
}
