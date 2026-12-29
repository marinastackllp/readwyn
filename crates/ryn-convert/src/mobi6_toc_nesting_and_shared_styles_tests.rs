use std::time::Duration;

use super::*;

/// Above `MAX_TOC_ENTRIES`.
const ENTRIES: usize = 100_010;

const STACK: usize = 512 * 1024 * 1024;

fn entry() -> TocEntry {
    TocEntry {
        label: String::new(),
        href: String::new(),
        children: Vec::new(),
    }
}

fn in_time<T: Send + 'static>(what: &str, f: impl FnOnce() -> T + Send + 'static) -> T {
    ryn_test_rules::cpu::within_on_stack(STACK, Duration::from_secs(2), what, f)
}

#[test]
fn fuzz_many_toc_entries_under_one_parent_nest_in_linear_time() {
    let entries: Vec<(Option<TocEntry>, u64, Option<usize>)> = (0..ENTRIES)
        .map(|i| {
            let mut e = entry();
            e.label = i.to_string();
            (Some(e), 1, (i > 0).then_some(0))
        })
        .collect();
    let shape = in_time("nest of many entries under one parent", move || {
        let toc = nest(entries);
        let labels = toc[0].children.iter().map(|e| e.label.clone());
        (toc.len(), labels.collect::<Vec<_>>())
    });
    assert_eq!(shape.0, 1);
    assert!(
        shape
            .1
            .into_iter()
            .eq((1..MAX_TOC_ENTRIES).map(|i| i.to_string())),
        "the children keep the order of the index"
    );
}

#[test]
fn fuzz_ever_deeper_toc_entries_nest_in_linear_time() {
    let entries: Vec<(Option<TocEntry>, u64, Option<usize>)> = (0..ENTRIES)
        .map(|i| (Some(entry()), i as u64, None))
        .collect();
    let shape = in_time("nest of entries of rising depth", move || {
        let toc = nest(entries);
        let count = toc.len();
        let mut levels = 0usize;
        let mut next = toc;
        while let Some(mut e) = next.pop() {
            levels += 1;
            next = std::mem::take(&mut e.children);
        }
        (count, levels)
    });
    assert_eq!(shape, (1, ENTRIES.min(MAX_TOC_DEPTH)));
}

#[test]
fn fuzz_a_chain_of_parents_nests_at_most_max_toc_depth_levels() {
    const COUNT: usize = 1000;
    let entries: Vec<(Option<TocEntry>, u64, Option<usize>)> = (0..COUNT)
        .map(|i| {
            let mut e = entry();
            e.label = i.to_string();
            (Some(e), 0, i.checked_sub(1))
        })
        .collect();
    let toc = nest(entries);
    assert_eq!(toc.len(), 1);
    let mut levels = 0usize;
    let mut total = 0usize;
    let mut level: Vec<TocEntry> = toc;
    loop {
        levels += 1;
        total += level.len();
        let Some(last) = level.last_mut() else { break };
        let deeper = std::mem::take(&mut last.children);
        if deeper.is_empty() {
            assert_eq!(level.first().map(|e| e.label.as_str()), Some("63"));
            assert_eq!(level.last().map(|e| e.label.as_str()), Some("999"));
            break;
        }
        assert!(level.iter().all(|e| e.children.is_empty()));
        level = deeper;
    }
    assert_eq!(levels, MAX_TOC_DEPTH);
    assert_eq!(total, COUNT);
}

#[test]
fn fuzz_a_large_style_goes_into_one_shared_style_sheet() {
    let style = "p { margin: 0 }\n".repeat(4096);
    let mut source = format!("<html><head><style>{style}</style></head><body>");
    for _ in 0..300 {
        source.push_str("<p>x</p><mbp:pagebreak/>");
    }
    source.push_str("<p>x</p></body></html>");
    let (nodes, head) = html::take_head(html::parse(&source));
    let parts = build_parts(
        nodes,
        &head,
        "Title",
        None,
        &["../styles/readwyn.css".into()],
    );
    assert!(shares_styles(&head.styles, parts.chapters.len()));
    for chapter in &parts.chapters {
        assert!(chapter.doc.styles.is_empty());
        assert_eq!(chapter.doc.stylesheets.len(), 2);
        assert_eq!(chapter.doc.stylesheets[0], "../styles/readwyn.css");
        assert!(chapter.doc.stylesheets[1].ends_with(SHARED_STYLES));
    }
    let sheet = shared_styles(&parts, &head).expect("the shared style sheet");
    assert_eq!(sheet.path, SHARED_STYLES);
    assert!(String::from_utf8(sheet.bytes).unwrap().contains("margin"));

    let (nodes, head) = html::take_head(html::parse(
        "<html><head><style>p { margin: 0 }</style></head><body><p>a</p><mbp:pagebreak/><p>b</p></body></html>",
    ));
    let parts = build_parts(nodes, &head, "Title", None, &[]);
    assert_eq!(parts.chapters.len(), 2);
    for chapter in &parts.chapters {
        assert_eq!(chapter.doc.styles, head.styles);
        assert!(chapter.doc.stylesheets.is_empty());
    }
    assert!(shared_styles(&parts, &head).is_none());
}

fn head_copies(parts: &Parts) -> usize {
    parts
        .chapters
        .iter()
        .map(|c| {
            c.doc.title.len()
                + c.doc.lang.as_ref().map_or(0, String::len)
                + c.doc
                    .body_attrs
                    .iter()
                    .map(|(n, v)| n.len() + v.len())
                    .sum::<usize>()
        })
        .sum()
}

fn pages(body: &str, breaks: usize) -> (Vec<Node>, html::Head) {
    let pages = "<p>x</p><mbp:pagebreak/>".repeat(breaks);
    html::take_head(html::parse(&format!(
        "<html>{body}{pages}<p>x</p></body></html>"
    )))
}

#[test]
fn fuzz_page_breaks_do_not_copy_large_head_values_into_every_chapter() {
    const VALUE: usize = 64 << 10;
    let large = "a".repeat(VALUE);
    let body =
        format!("<body class=\"{large}\" lang=\"{large}\" xml:lang=\"{large}\" dir=\"{large}\">");
    let (nodes, head) = pages(&body, 100);
    assert_eq!(head.body_attrs.len(), 4, "the body has its attributes");
    let parts = build_parts(nodes, &head, &large, Some(&large), &[]);
    assert_eq!(parts.chapters.len(), 101);
    for chapter in &parts.chapters {
        assert!(chapter.doc.lang.is_none());
        assert!(chapter.doc.body_attrs.is_empty());
        assert_eq!(chapter.doc.title, large[..MAX_HEAD_VALUE]);
    }
}

#[test]
fn fuzz_the_titles_of_many_chapters_stay_within_a_total() {
    let (nodes, head) = pages("<body>", 5_000);
    let title = "é".repeat(MAX_HEAD_VALUE / 2);
    let parts = build_parts(nodes, &head, &title, None, &[]);
    assert_eq!(parts.chapters.len(), 5_001);
    let kept = head_copies(&parts);
    assert!(
        kept <= MAX_HEAD_COPIES && MAX_HEAD_COPIES < 5_001 * title.len(),
        "the chapters keep {kept} bytes of titles"
    );
}

#[test]
fn each_chapter_keeps_the_values_of_a_real_head() {
    let (nodes, head) = pages("<body class=\"calibre\" dir=\"rtl\" xml:lang=\"ar-EG\">", 1);
    let title = "A Title of a Book, with a Subtitle That Is Rather Long";
    let parts = build_parts(nodes, &head, title, Some("ar-EG"), &[]);
    assert_eq!(parts.chapters.len(), 2);
    for chapter in &parts.chapters {
        assert_eq!(chapter.doc.title, title);
        assert_eq!(chapter.doc.lang.as_deref(), Some("ar-EG"));
        assert_eq!(
            chapter.doc.body_attrs,
            vec![
                ("class".to_owned(), "calibre".to_owned()),
                ("dir".to_owned(), "rtl".to_owned()),
                ("xml:lang".to_owned(), "ar-EG".to_owned()),
            ]
        );
    }
}
