//! The authors and the keywords of the Info dictionary keep at most `MAX_METADATA_LIST`
//! entries each, as the lists of an EPUB do.

use super::*;

#[test]
fn sec_authors_and_keywords_keep_at_most_the_list_limit() {
    // A hostile file lists 100,000 authors and 100,000 keywords, and the library, the
    // event log, and the converted book repeat each one.
    let count = MAX_METADATA_LIST + 500;
    let authors: Vec<String> = (0..count).map(|i| format!("Author {i}")).collect();
    let keywords: Vec<String> = (0..count).map(|i| format!("subject-{i}")).collect();
    let source = format!(
        "%PDF-1.4\n1 0 obj << /Type /Catalog >> endobj\n\
         2 0 obj << /Title (Zoo Book) /Author ({}) /Keywords ({}) >> endobj\n\
         trailer << /Root 1 0 R /Info 2 0 R >>\n",
        authors.join(", "),
        keywords.join("; ")
    );
    let meta = read_metadata_bytes(source.as_bytes()).unwrap();
    assert_eq!(meta.authors.len(), MAX_METADATA_LIST);
    assert_eq!(meta.authors[0], "Author 0");
    assert_eq!(meta.subjects.len(), MAX_METADATA_LIST);
    assert_eq!(meta.subjects[0], "subject-0");
}

#[test]
fn sec_a_name_does_not_grow_with_each_ending_of_a_hostile_field() {
    let field = format!("Ann Lee{}", ", MA".repeat(100_000));
    let longest = split_authors(&field).iter().map(String::len).max();
    assert!(longest < Some(300), "{longest:?}");
}
