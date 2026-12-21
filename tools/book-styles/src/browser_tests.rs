use super::*;

#[test]
fn the_style_sheet_of_the_tool_sets_the_typography_of_the_reader() {
    let css = user_css(Path::new("/fonts"));
    assert!(css.contains("url(\"file:///fonts/Literata-Regular.ttf\")"));
    assert!(css.contains("font-size: 19px !important"));
    assert!(css.contains(&format!(
        "line-height: {} !important",
        readwyn::line_spacing()
    )));
    let script = script(&css);
    assert!(!script.contains("__CSS__") && !script.contains("__MAX__"));
}

#[test]
#[ignore = "on request, a browser: runs headless Chrome; cargo test -p ryn-book-styles -- --ignored"]
fn the_browser_gives_the_column_and_the_styles_of_a_chapter() {
    let dir = std::env::temp_dir().join(format!("book-styles-test-{}", std::process::id()));
    fs::create_dir_all(&dir).expect("a folder");
    let page = dir.join("c.xhtml");
    fs::write(
        &page,
        r#"<?xml version="1.0" encoding="utf-8"?>
<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops">
<head><style>p.c { text-align: center; font-size: 2em; }</style></head>
<body><p class="c" epub:type="z3998:signature">Centred</p><p>Plain text.</p></body></html>"#,
    )
    .expect("a page");
    let fonts = crate::list::repo().join("crates/ryn-ui/assets/fonts");
    let mut chrome = Chrome::start().expect("Chrome starts");
    let (column, record) = chrome
        .render(&page, &script(&user_css(&fonts)))
        .expect("the page renders");
    fs::remove_dir_all(&dir).ok();
    assert_eq!(column.width(), WIDTH as u32);
    let first = &record.elements[0];
    assert_eq!(first.align, "center");
    assert_eq!(first.ty, "z3998:signature");
    assert_eq!(
        first.size,
        2.0 * FONT_SIZE,
        "the size of the body is the size of the reader"
    );
    assert_eq!(first.text, "Centred Plain text.");
}
