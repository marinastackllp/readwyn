#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_api::Timestamp;
use ryn_server::opds::feed::{
    ACQUISITION, Feed, Link, NAVIGATION, Paging, navigation_entry, opensearch,
};

// The feeds of the catalogue carry text from book files and from the owner: titles,
// authors, names of libraries, series, and shelves. With any text, a feed and an
// OpenSearch description must be well-formed XML.
fuzz_target!(|data: &[u8]| {
    if data.len() < 16 {
        return;
    }
    let stamp = i64::from_le_bytes(data[0..8].try_into().unwrap());
    let total = u32::from_le_bytes(data[8..12].try_into().unwrap());
    let page = u32::from_le_bytes(data[12..16].try_into().unwrap());
    let text = String::from_utf8_lossy(&data[16..]);
    let mut parts = text.split('\u{0}');
    let title = parts.next().unwrap_or_default();
    let id = parts.next().unwrap_or_default();
    let href = parts.next().unwrap_or_default();
    let content = parts.next().unwrap_or_default();
    let name = parts.next().unwrap_or_default();
    let _ = ryn_parse::escape::xml(&text);
    let mut link = Link::new("subsection", href, ACQUISITION).titled(title);
    link.length = Some(u64::from(total));
    let entry = navigation_entry(id, title, Timestamp(stamp), link.clone(), content);
    let feed = Feed {
        id: id.to_owned(),
        title: title.to_owned(),
        updated: Timestamp(stamp),
        kind: NAVIGATION,
        path: href.to_owned(),
        start: "/opds".to_owned(),
        author: name.to_owned(),
        links: vec![link],
        paging: Some(Paging {
            total,
            // `Paging` takes the constants of the catalogue, never 0.
            per_page: (page % 200).max(1),
            page,
        }),
        entries: vec![entry],
    };
    let xml = feed.xml();
    if let Err(error) = roxmltree::Document::parse(&xml) {
        panic!("the feed is not well-formed XML: {error}\n{xml}");
    }
    let search = opensearch(name, content, href);
    if let Err(error) = roxmltree::Document::parse(&search) {
        panic!("the OpenSearch description is not well-formed XML: {error}\n{search}");
    }
});
