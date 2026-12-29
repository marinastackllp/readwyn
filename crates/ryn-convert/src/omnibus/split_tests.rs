use super::super::pages_of_the_reading_order_tests::{XHTML, book, page};
use super::*;

#[test]
fn a_cut_repeats_the_open_parents_without_their_ids() {
    let html = "<?xml version=\"1.0\"?><html><head><title>t</title></head><body class=\"b\"><section id=\"s\" class=\"part\"><h1>One</h1><p>a</p><div class=\"w\"><h2 id=\"two\">Two</h2><p>b</p></div></section></body></html>";
    let wanted: HashSet<&str> = ["two"].into();
    let s = scan(html, &wanted);
    let cut = &s.cuts["two"];
    assert_eq!(cut.open, ["section", "div"]);
    let first = piece(html, s.body_end.unwrap(), None, Some(cut));
    let second = piece(html, s.body_end.unwrap(), Some(cut), None);
    assert_eq!(
        first,
        "<?xml version=\"1.0\"?><html><head><title>t</title></head><body class=\"b\"><section id=\"s\" class=\"part\"><h1>One</h1><p>a</p><div class=\"w\"></div></section>\n</body>\n</html>\n"
    );
    assert_eq!(
        second,
        "<?xml version=\"1.0\"?><html><head><title>t</title></head><body class=\"b\"><section class=\"part\"><div class=\"w\"><h2 id=\"two\">Two</h2><p>b</p></div></section></body></html>"
    );
    let text = |h: &str| ChapterText::parse(h).text();
    assert_eq!(text(&first), "One a");
    assert_eq!(text(&second), "Two b");
}

#[test]
fn a_page_of_a_split_names_its_drawings_formulas_and_scripts() {
    for (body, original, expected) in [
        ("<p>Words.</p>", &["svg", "scripted"][..], &[][..]),
        ("<svg/>", &["svg"], &["svg"]),
        ("<svg/><math/>", &[], &["svg", "mathml"]),
        ("<script>1</script>", &[], &["scripted"]),
        ("<form></form>", &["nav", "own:x"], &["own:x", "scripted"]),
    ] {
        let original: Vec<String> = original.iter().map(|&p| p.to_owned()).collect();
        assert_eq!(document_properties(body, &original), expected, "{body}");
    }
}

#[test]
fn a_new_book_keeps_the_entry_under_an_entry_of_another_book() {
    let entry = |href: &str, children: Vec<TocEntry>| TocEntry {
        label: href.to_owned(),
        href: format!("OEBPS/{href}"),
        children,
    };
    let manifest = format!(
        r#"<item id="c1" href="ch1.xhtml" media-type="{XHTML}"/><item id="c2" href="ch2.xhtml" media-type="{XHTML}"/>"#
    );
    let files = ["ch1.xhtml", "ch2.xhtml"].map(|name| (name, page(name, "<p>Words.</p>")));
    let source = Source::read(&book("Two", &manifest, &["c1", "c2"], &[], &files)).unwrap();
    let contents = [entry("ch1.xhtml", vec![entry("ch2.xhtml", Vec::new())])];
    let second = Piece {
        doc: 1,
        starts_at_top: true,
        ids: HashSet::new(),
        html: String::new(),
    };
    let in_book = HashMap::from([("OEBPS/ch2.xhtml", &second)]);
    let toc = part_toc(
        &contents,
        &mut |_, _| Target::Keep,
        &source,
        "OEBPS/",
        &in_book,
    );
    let labels: Vec<&str> = toc.iter().map(|e| e.label.as_str()).collect();
    assert_eq!(labels, ["ch2.xhtml"]);
}
