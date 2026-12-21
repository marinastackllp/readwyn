//! A list of `ComicInfo.xml` keeps at most `MAX_METADATA_LIST` items.

use super::*;

#[test]
fn a_list_keeps_at_most_the_limit_of_a_metadata_list() {
    let writers: Vec<String> = (0..MAX_METADATA_LIST + 50)
        .map(|i| format!("Writer {i}"))
        .collect();
    let xml = format!(
        "<ComicInfo><Writer>{}</Writer><Genre>{}</Genre></ComicInfo>",
        writers.join(", "),
        writers.join(",")
    );
    let info = parse_comic_info(xml.as_bytes()).unwrap();
    assert_eq!(info.writers.len(), MAX_METADATA_LIST);
    assert_eq!(info.writers[0], "Writer 0");
    assert_eq!(info.genres.len(), MAX_METADATA_LIST);
}
