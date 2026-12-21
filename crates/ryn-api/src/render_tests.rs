use super::*;

/// A chapter as a server before the structure of the page sent it: no language, no
/// formulas, no list places, and no header cells.
const OLD_CHAPTER: &str = r#"{"index":0,"path":"c.xhtml","blocks":[
    {"text":{"role":"list-item","align":"start","text_indent":0.0,"margin_left":1.6,
     "space_before":0.0,"space_after":0.0,"scale":1.0,"marker":"•",
     "inlines":[{"text":{"text":"One","start":0,"style":{"italic":false,"bold":false,
     "small_caps":false,"monospace":false,"superscript":false,"subscript":false,
     "underline":false,"strikethrough":false,"scale":1.0},"link":null}}]}},
    {"table":{"rows":[]}}],
    "highlights":[],"length":3}"#;

#[test]
fn a_chapter_without_the_structure_of_the_page_still_reads() {
    let chapter: RenderChapter = serde_json::from_str(OLD_CHAPTER).unwrap();
    assert_eq!(chapter.lang, None);
    assert!(chapter.formulas.is_empty());
    let RenderBlock::Text(block) = &chapter.blocks[0] else {
        panic!("a text block");
    };
    assert!(block.lists.is_empty());
    let Inline::Text(run) = &block.inlines[0] else {
        panic!("a run");
    };
    assert_eq!((run.lang.as_ref(), run.formula), (None, None));
    assert_eq!(
        chapter.blocks[1],
        RenderBlock::Table {
            rows: Vec::new(),
            headers: Vec::new(),
            style: TableStyle::default(),
        }
    );
}

#[test]
fn a_chapter_without_structure_writes_no_new_field() {
    let chapter: RenderChapter = serde_json::from_str(OLD_CHAPTER).unwrap();
    let json = serde_json::to_string(&chapter).unwrap();
    for field in [
        "\"lang\"",
        "\"formula",
        "\"lists\"",
        "\"headers\"",
        "\"medium\"",
        "\"transform\"",
        "\"before\"",
        "\"after\"",
        "\"margin_right\"",
        "\"width\"",
        "\"place\"",
    ] {
        assert!(!json.contains(field), "{field} in {json}");
    }
}

/// A run of weight 500 (`font-weight: 500`, the chapter title of `.prose h2`) keeps its
/// weight on the way from a server to the app. A run without the field is not medium.
#[test]
fn a_medium_run_keeps_its_weight_and_a_run_without_it_is_not_medium() {
    let chapter: RenderChapter = serde_json::from_str(OLD_CHAPTER).unwrap();
    let RenderBlock::Text(block) = &chapter.blocks[0] else {
        panic!("a text block");
    };
    let Inline::Text(run) = &block.inlines[0] else {
        panic!("a run");
    };
    assert!(!run.style.medium);
    let style = RunStyle {
        medium: true,
        scale: 1.0,
        ..RunStyle::default()
    };
    let json = serde_json::to_string(&style).unwrap();
    assert_eq!(serde_json::from_str::<RunStyle>(&json).unwrap(), style);
}

#[test]
fn a_web_link_is_an_http_https_or_mailto_address() {
    assert_eq!(
        web_link_address(" https://example.com/a?b=1#c "),
        Some("https://example.com/a?b=1#c")
    );
    assert_eq!(
        web_link_address("HTTP://example.com"),
        Some("HTTP://example.com")
    );
    assert_eq!(
        web_link_address("mailto:keeper@example.com"),
        Some("mailto:keeper@example.com")
    );
    for refused in [
        "javascript:alert(1)",
        "file:///etc/hosts",
        "ftp://example.com",
        "data:text/html,x",
        "https://",
        "mailto:",
        "https://example.com/a b",
        "https://example.com/\u{7}",
        "chapter2.xhtml#x",
        "#note",
        "",
    ] {
        assert_eq!(web_link_address(refused), None, "{refused}");
    }
    let long = format!("https://example.com/{}", "a".repeat(MAX_WEB_LINK_BYTES));
    assert_eq!(web_link_address(&long), None, "an address that is too long");
}

#[test]
fn a_link_of_an_older_server_has_no_address_and_a_web_link_reads_in_an_older_app() {
    let old: LinkTarget =
        serde_json::from_str(r#"{"chapter":2,"offset":7,"footnote":null}"#).unwrap();
    assert_eq!(old.web, None);
    let web = LinkTarget {
        chapter: 1,
        offset: 40,
        footnote: None,
        web: Some("https://example.com".to_owned()),
    };
    let json = serde_json::to_string(&web).unwrap();
    assert!(json.contains(r#""web":"https://example.com""#), "{json}");
    let inside = serde_json::to_string(&old).unwrap();
    assert!(
        !inside.contains("web"),
        "a link inside the book sends no address: {inside}"
    );
}

/// The styles of a book (`docs/reading/reader.md`, "The styles of a book") keep their
/// values on the way from a server to the app, and an older chapter reads without them.
#[test]
fn the_styles_of_a_book_keep_their_values_and_an_old_chapter_has_none() {
    let chapter: RenderChapter = serde_json::from_str(OLD_CHAPTER).unwrap();
    let RenderBlock::Text(block) = &chapter.blocks[0] else {
        panic!("a text block");
    };
    assert_eq!(
        (block.margin_right, block.width, block.place),
        (0.0, None, BlockPlace::Start)
    );
    let Inline::Text(run) = &block.inlines[0] else {
        panic!("a run");
    };
    assert_eq!(
        (run.style.transform, &run.before, &run.after),
        (TextTransform::None, &None, &None)
    );
    let styled = RenderChapter {
        blocks: vec![
            RenderBlock::Text(TextBlock {
                margin_right: 2.0,
                width: Some(Length::Percent(60.0)),
                place: BlockPlace::Center,
                inlines: vec![Inline::Text(StyledRun {
                    text: "Exit".into(),
                    style: RunStyle {
                        transform: TextTransform::Uppercase,
                        scale: 1.0,
                        ..RunStyle::default()
                    },
                    before: Some("(".into()),
                    after: Some(")".into()),
                    ..StyledRun::default()
                })],
                ..TextBlock::default()
            }),
            RenderBlock::Image(ImageBlock {
                css_width: Some(Length::Em(10.0)),
                max_width: Some(Length::Percent(25.0)),
                place: Some(BlockPlace::End),
                ..ImageBlock::default()
            }),
            RenderBlock::Rule {
                offset: 4,
                width: Some(Length::Percent(25.0)),
                space: None,
            },
        ],
        ..RenderChapter::default()
    };
    let json = serde_json::to_string(&styled).unwrap();
    assert_eq!(
        serde_json::from_str::<RenderChapter>(&json).unwrap(),
        styled
    );
}

#[test]
fn a_length_resolves_in_ems_or_in_the_width() {
    assert_eq!(Length::Em(2.0).resolve(16.0, 500.0), 32.0);
    assert_eq!(Length::Percent(25.0).resolve(16.0, 500.0), 125.0);
}
