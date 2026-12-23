use super::*;

#[test]
fn finds_the_targets_of_filepos_links() {
    let text = b"<a filepos=0000000042>x</a><reference filepos='7'/><a FILEPOS=\"12\">";
    assert_eq!(
        filepos_targets(text).into_iter().collect::<Vec<_>>(),
        vec![7, 12, 42]
    );
}

#[test]
fn anchors_go_before_tags_and_after_page_breaks() {
    let text = b"<p>ab</p><mbp:pagebreak/><p>cd</p>";
    let out = insert_anchors(text, &[2, 9, 29].into_iter().collect());
    let out = String::from_utf8(out).unwrap();
    assert_eq!(
        out,
        "<a id=\"ryn-fp2\"></a><p>ab</p><mbp:pagebreak/><a id=\"ryn-fp9\"></a><p>c<a id=\"ryn-fp29\"></a>d</p>"
    );
}

#[test]
fn nests_entries_by_parent_or_by_depth() {
    let e = |l: &str| {
        Some(TocEntry {
            label: l.into(),
            href: String::new(),
            children: vec![],
        })
    };
    let by_parent = nest(vec![
        (e("1"), 0, None),
        (e("1.1"), 1, Some(0)),
        (e("2"), 0, None),
        (e("1.2"), 1, Some(0)),
    ]);
    assert_eq!(by_parent.len(), 2);
    assert_eq!(by_parent[0].children.len(), 2);
    let by_depth = nest(vec![
        (e("1"), 0, None),
        (e("1.1"), 1, None),
        (e("2"), 0, None),
    ]);
    assert_eq!(by_depth.len(), 2);
    assert_eq!(by_depth[0].children[0].label, "1.1");
}

#[test]
fn an_anchor_in_a_head_without_its_end_tag_goes_into_the_body() {
    let text = b"<html><head><title>T</title><body><p>ab</p></body></html>";
    let out = insert_anchors(text, &[8].into_iter().collect());
    assert_eq!(
        String::from_utf8(out).unwrap(),
        "<html><head><title>T</title><body><a id=\"ryn-fp8\"></a><p>ab</p></body></html>"
    );
}
