use super::*;

#[test]
fn strip_removes_whole_elements_only() {
    let mut xml = "<m><dc:title>A</dc:title><dc:titles>B</dc:titles><dc:title id=\"x\"/><meta name=\"calibre:series\" content=\"S\"/><meta name=\"cover\" content=\"c\"/></m>".to_owned();
    let end = xml.len() - 4;
    let end = strip(&mut xml, "dc:title", 3, end, |_| true);
    strip(&mut xml, "meta", 3, end, |t| {
        attribute(t, "name") == Some("calibre:series")
    });
    assert_eq!(
        xml,
        "<m><dc:titles>B</dc:titles><meta name=\"cover\" content=\"c\"/></m>"
    );
}

#[test]
fn start_tag_skips_prefixes() {
    let xml = "<?xml?><opf:package unique-identifier=\"id\"><opf:metadata a=\"1\">";
    let (open, close) = start_tag(xml, "metadata", 0).unwrap();
    assert_eq!(&xml[open..close], "<opf:metadata a=\"1\">");
}
