use super::*;

#[test]
fn text_is_escaped_for_xml() {
    assert_eq!(
        escape::xml("Pride & <Prejudice> \"1\" 'x'\u{1}"),
        "Pride &amp; &lt;Prejudice&gt; &quot;1&quot; &apos;x&apos;"
    );
}

#[test]
fn a_date_is_rfc_3339_in_utc() {
    assert_eq!(date(Timestamp(1_800_000_000_000)), "2027-01-15T08:00:00Z");
}

#[test]
fn paging_counts_the_pages() {
    let paging = Paging {
        total: 101,
        per_page: 50,
        page: 3,
    };
    assert_eq!(paging.last(), 3);
    assert_eq!(paging.offset(), 100);
    let empty = Paging {
        total: 0,
        per_page: 50,
        page: 1,
    };
    assert_eq!(empty.last(), 1);
    let far = Paging {
        total: 10,
        per_page: 50,
        page: u32::MAX,
    };
    assert_eq!(far.offset(), u32::MAX);
    assert!(far.xml_index() > 0);
}
