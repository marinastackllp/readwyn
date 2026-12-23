use std::time::Duration;

use super::*;

/// The count of table-of-contents entries in the tests of `nest`. An NCX entry with an
/// empty name, one control byte, a byte offset, and a parent (or a depth) takes 4 to 6
/// bytes of a data record and 2 bytes of its IDXT table, so a file of about 2 MB holds
/// this many entries.
const ENTRIES: usize = 300_000;

/// The stack of the conversion thread (`STACK` of `crates/ryn-convert/src/lib.rs`).
const STACK: usize = 512 * 1024 * 1024;

fn entry() -> TocEntry {
    TocEntry {
        label: String::new(),
        href: String::new(),
        children: Vec::new(),
    }
}

/// Runs `f` on a thread with the stack of the conversion thread, and gives its result if
/// it took less than 10 s of a CPU (`ryn_test_rules::cpu`). Over it, `nest` is quadratic.
fn within_10_s<T: Send + 'static>(what: &str, f: impl FnOnce() -> T + Send + 'static) -> T {
    ryn_test_rules::cpu::within_on_stack(STACK, Duration::from_secs(10), what, f)
}

#[test]
fn fuzz_many_toc_entries_under_one_parent_nest_in_linear_time() {
    let entries: Vec<(Option<TocEntry>, u64, Option<usize>)> = (0..ENTRIES)
        .map(|i| (Some(entry()), 1, (i > 0).then_some(0)))
        .collect();
    let shape = within_10_s("nest of many entries under one parent", move || {
        let toc = nest(entries);
        (toc.len(), toc.first().map_or(0, |e| e.children.len()))
    });
    assert_eq!(shape, (1, ENTRIES.min(MAX_TOC_ENTRIES) - 1));
}

#[test]
fn fuzz_ever_deeper_toc_entries_nest_in_linear_time() {
    let entries: Vec<(Option<TocEntry>, u64, Option<usize>)> = (0..ENTRIES)
        .map(|i| (Some(entry()), i as u64, None))
        .collect();
    let shape = within_10_s("nest of entries of rising depth", move || {
        let toc = nest(entries);
        let count = toc.len();
        // Take the chain apart one level at a time, so that the drop does not recurse.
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
fn fuzz_page_breaks_do_not_copy_a_large_style_into_every_chapter() {
    let style = "p { margin: 0 }\n".repeat(4096);
    let mut source = format!("<html><head><style>{style}</style></head><body>");
    for _ in 0..1000 {
        source.push_str("<p>x</p><mbp:pagebreak/>");
    }
    source.push_str("<p>x</p></body></html>");
    let (nodes, head) = html::take_head(html::parse(&source));
    let parts = build_parts(nodes, &head, "Title", None, &[]);
    assert!(
        parts.chapters.len() > 100,
        "precondition: the page breaks split the document ({} chapters)",
        parts.chapters.len()
    );
    let kept: usize = parts
        .chapters
        .iter()
        .map(|c| c.doc.styles.iter().map(String::len).sum::<usize>())
        .sum();
    assert!(
        kept <= 16 * source.len(),
        "a document of {} bytes keeps {kept} bytes of styles in {} chapters",
        source.len(),
        parts.chapters.len()
    );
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
            // The deepest level holds the entries after the first `MAX_TOC_DEPTH - 1`, in
            // their order.
            assert_eq!(level.first().map(|e| e.label.as_str()), Some("63"));
            assert_eq!(level.last().map(|e| e.label.as_str()), Some("999"));
            break;
        }
        // Only the last entry of a level above the deepest has children.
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
    for _ in 0..1000 {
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
    // The resource follows from the links of the chapters.
    let sheet = shared_styles(&parts, &head).expect("the shared style sheet");
    assert_eq!(sheet.path, SHARED_STYLES);
    assert!(String::from_utf8(sheet.bytes).unwrap().contains("margin"));

    // A small style stays in each chapter.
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

/// The bytes of the title, the language, and the `body` attributes that the chapters of
/// `parts` repeat in all.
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

#[test]
fn fuzz_page_breaks_do_not_copy_large_head_values_into_every_chapter() {
    let large = "a".repeat(1 << 20);
    let mut source = format!(
        "<html><body class=\"{large}\" lang=\"{large}\" xml:lang=\"{large}\" dir=\"{large}\">"
    );
    for _ in 0..1000 {
        source.push_str("<p>x</p><mbp:pagebreak/>");
    }
    source.push_str("<p>x</p></body></html>");
    let (nodes, head) = html::take_head(html::parse(&source));
    assert_eq!(
        head.body_attrs.len(),
        4,
        "precondition: the body is unwrapped and keeps its attributes"
    );
    let parts = build_parts(nodes, &head, &large, Some(&large), &[]);
    assert!(
        parts.chapters.len() > 100,
        "precondition: the page breaks split the document ({} chapters)",
        parts.chapters.len()
    );
    let kept = head_copies(&parts);
    assert!(
        kept <= 16 * source.len(),
        "a document of {} bytes keeps {kept} bytes of head values in {} chapters",
        source.len(),
        parts.chapters.len()
    );
    for chapter in &parts.chapters {
        assert!(chapter.doc.lang.is_none());
        assert!(chapter.doc.body_attrs.is_empty());
        assert!(!chapter.doc.title.is_empty());
    }

    // Many chapters: the cap of the title shrinks, and the copies stay within the budget.
    let mut source = String::from("<html><body>");
    for _ in 0..20_000 {
        source.push_str("<p>x</p><mbp:pagebreak/>");
    }
    source.push_str("<p>x</p></body></html>");
    let (nodes, head) = html::take_head(html::parse(&source));
    let title = "é".repeat(2048);
    let parts = build_parts(nodes, &head, &title, None, &[]);
    // `MAX_PARTS` joins the 20,001 parts into fewer chapters, still more than the
    // chapters whose titles fit whole into `MAX_HEAD_COPIES`.
    assert!(parts.chapters.len() > MAX_PARTS / 2);
    assert!(parts.chapters.len() * title.len() > MAX_HEAD_COPIES);
    let kept = head_copies(&parts);
    assert!(
        kept <= MAX_HEAD_COPIES,
        "{} chapters keep {kept} bytes of titles",
        parts.chapters.len()
    );

    // The values of a real book stay as they are.
    let (nodes, head) = html::take_head(html::parse(
        "<html><body class=\"calibre\" dir=\"rtl\" xml:lang=\"ar-EG\"><p>a</p><mbp:pagebreak/><p>b</p></body></html>",
    ));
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
