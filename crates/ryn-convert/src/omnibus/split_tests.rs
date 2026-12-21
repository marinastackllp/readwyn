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
