use std::time::Duration;

use ryn_fixtures::books::{BookSpec, MobiCompression, mobi};

const SUBJECTS: usize = 400_000;

const TIME_LIMIT: Duration = Duration::from_secs(30);

#[test]
fn sec_many_exth_subjects_convert_in_linear_time() {
    let mut spec = BookSpec::new("Many Subjects", "An Author");
    let subjects: Vec<String> = (0..SUBJECTS).map(|i| format!("s{i}")).collect();
    spec.subjects = vec![subjects.join(";")];
    let file = mobi(&spec, MobiCompression::None);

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
