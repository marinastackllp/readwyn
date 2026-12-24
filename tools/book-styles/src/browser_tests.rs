use std::net::{TcpListener, UdpSocket};
use std::sync::{Mutex, PoisonError};

use super::*;

/// Two instances of Chrome in one process would share the profile folder.
static ONE_CHROME: Mutex<()> = Mutex::new(());

fn fonts() -> PathBuf {
    crate::list::repo().join("crates/ryn-ui/assets/fonts")
}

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
    let _one = ONE_CHROME.lock().unwrap_or_else(PoisonError::into_inner);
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
    let mut chrome = Chrome::start().expect("Chrome starts");
    let (column, record) = chrome
        .render(&page, &script(&user_css(&fonts())))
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

#[test]
#[ignore = "on request, a browser: runs headless Chrome; cargo test -p ryn-book-styles -- --ignored"]
fn a_chapter_reads_no_file_outside_its_book() {
    let _one = ONE_CHROME.lock().unwrap_or_else(PoisonError::into_inner);
    let dir = std::env::temp_dir().join(format!("book-styles-files-{}", std::process::id()));
    let book = dir.join("book");
    fs::create_dir_all(&book).expect("a folder");
    fs::write(dir.join("notes.txt"), "a private note").expect("a file");
    let page = book.join("c.xhtml");
    fs::write(
        &page,
        r#"<html xmlns="http://www.w3.org/1999/xhtml"><body><p id="p">Nothing read.</p><script>
const request = new XMLHttpRequest();
request.open('GET', '../notes.txt', false);
request.send();
document.getElementById('p').textContent = request.responseText;
</script></body></html>"#,
    )
    .expect("a page");
    let mut chrome = Chrome::start().expect("Chrome starts");
    let (_, record) = chrome
        .render(&page, &script(&user_css(&fonts())))
        .expect("the page renders");
    let loaded = chrome
        .call(
            "Runtime.evaluate",
            json!({"expression": "[...document.fonts].some(f => f.status === 'loaded')"}),
        )
        .expect("the state of the fonts");
    fs::remove_dir_all(&dir).ok();
    assert_eq!(record.elements[0].text, "Nothing read.");
    assert_eq!(
        loaded["result"]["value"], true,
        "the page has the fonts of the reader"
    );
}

#[test]
#[ignore = "on request, a browser: runs headless Chrome; cargo test -p ryn-book-styles -- --ignored"]
fn a_chapter_reaches_no_other_computer() {
    let _one = ONE_CHROME.lock().unwrap_or_else(PoisonError::into_inner);
    let web = TcpListener::bind("127.0.0.1:0").expect("a TCP port");
    let stun = UdpSocket::bind("127.0.0.1:0").expect("a UDP port");
    let web_port = web.local_addr().expect("an address").port();
    let stun_port = stun.local_addr().expect("an address").port();
    let (send, asked) = channel();
    std::thread::spawn(move || {
        for connection in web.incoming() {
            if connection.is_err() || send.send(()).is_err() {
                break;
            }
        }
    });
    let dir = std::env::temp_dir().join(format!("book-styles-net-{}", std::process::id()));
    fs::create_dir_all(&dir).expect("a folder");
    let page = dir.join("c.xhtml");
    fs::write(
        &page,
        format!(
            r#"<html xmlns="http://www.w3.org/1999/xhtml"><body><p>Text.</p>
<img src="http://127.0.0.1:{web_port}/a.png" alt=""/></body></html>"#
        ),
    )
    .expect("a page");
    let mut chrome = Chrome::start().expect("Chrome starts");
    let (_, record) = chrome
        .render(&page, &script(&user_css(&fonts())))
        .expect("the page renders");
    let gathered = chrome
        .call(
            "Runtime.evaluate",
            json!({"awaitPromise": true, "expression": format!(
                "new Promise(done => {{
                   const peer = new RTCPeerConnection(
                     {{ iceServers: [{{ urls: 'stun:127.0.0.1:{stun_port}' }}] }});
                   peer.onicegatheringstatechange =
                     () => peer.iceGatheringState === 'complete' && done('complete');
                   peer.createDataChannel('a');
                   peer.createOffer().then(offer => peer.setLocalDescription(offer));
                 }})"
            )}),
        )
        .expect("the state of the connection");
    fs::remove_dir_all(&dir).ok();
    assert_eq!(record.elements[0].text, "Text.");
    assert_eq!(gathered["result"]["value"], "complete");
    let requests = asked.try_iter().count();
    stun.set_nonblocking(true)
        .expect("a socket that does not wait");
    let packets = usize::from(stun.recv(&mut [0; 64]).is_ok());
    assert_eq!((requests, packets), (0, 0), "(web requests, UDP packets)");
}

#[test]
fn a_font_folder_with_the_signs_of_a_url_gives_the_fonts() {
    let css = user_css(Path::new("/C# books?/a%20b"));
    assert!(css.contains("url(\"file:///C%23%20books%3F/a%2520b/Literata-Regular.ttf\")"));
}

#[test]
#[ignore = "on request, a browser: runs headless Chrome; cargo test -p ryn-book-styles -- --ignored"]
fn a_chapter_whose_path_has_the_signs_of_a_url_renders() {
    let _one = ONE_CHROME.lock().unwrap_or_else(PoisonError::into_inner);
    let dir = tempfile::tempdir().expect("a folder");
    let book = dir.path().join("What If?");
    fs::create_dir(&book).expect("a folder");
    let page = book.join("c#1%20.xhtml");
    fs::write(
        &page,
        r#"<html xmlns="http://www.w3.org/1999/xhtml"><body><p>The chapter.</p></body></html>"#,
    )
    .expect("a page");
    let mut chrome = Chrome::start().expect("Chrome starts");
    let (_, record) = chrome
        .render(&page, &script(&user_css(&fonts())))
        .expect("the page renders");
    assert_eq!(record.elements[0].text, "The chapter.");
}

#[test]
#[ignore = "on request, a browser: runs headless Chrome; cargo test -p ryn-book-styles -- --ignored"]
fn a_page_that_chrome_cannot_open_is_an_error() {
    let _one = ONE_CHROME.lock().unwrap_or_else(PoisonError::into_inner);
    let dir = tempfile::tempdir().expect("a folder");
    let mut chrome = Chrome::start().expect("Chrome starts");
    let error = chrome
        .render(&dir.path().join("none.xhtml"), &script(&user_css(&fonts())))
        .expect_err("no page");
    assert!(error.contains("ERR_FILE_NOT_FOUND"), "{error}");
    let page = dir.path().join("c.xhtml");
    fs::write(
        &page,
        r#"<html xmlns="http://www.w3.org/1999/xhtml"><body><p>The chapter.</p></body></html>"#,
    )
    .expect("a page");
    let (_, record) = chrome
        .render(&page, &script(&user_css(&fonts())))
        .expect("the next page renders");
    assert_eq!(record.elements[0].text, "The chapter.");
}

#[test]
#[ignore = "on request, a browser: runs headless Chrome; cargo test -p ryn-book-styles -- --ignored"]
fn a_text_is_cut_at_a_whole_character() {
    let _one = ONE_CHROME.lock().unwrap_or_else(PoisonError::into_inner);
    let dir = tempfile::tempdir().expect("a folder");
    let page = dir.path().join("c.xhtml");
    let text = format!("{}\u{1F600} and more", "a".repeat(59));
    fs::write(
        &page,
        format!(
            r#"<html xmlns="http://www.w3.org/1999/xhtml"><body><p>{text}</p>
<p style="display: none">{text}</p><p id="half"></p><script>
document.getElementById('half').textContent = 'half \ud83d';
</script></body></html>"#
        ),
    )
    .expect("a page");
    let mut chrome = Chrome::start().expect("Chrome starts");
    let (_, record) = chrome
        .render(&page, &script(&user_css(&fonts())))
        .expect("the page renders");
    let cut = format!("{}\u{1F600}", "a".repeat(59));
    assert_eq!(record.elements[0].text, cut);
    assert_eq!(record.elements[1].raw, cut);
    assert_eq!(record.elements[2].text, "half \u{FFFD}");
}

fn laid_out(dir: &Path, chapter: &str, page: &str) -> PathBuf {
    let epub = dir.join("book.epub");
    let package = format!(
        r#"<package xmlns="http://www.idpf.org/2007/opf" version="3.0"><manifest>
<item id="c" href="{chapter}" media-type="application/xhtml+xml"/></manifest>
<spine><itemref idref="c"/></spine></package>"#
    );
    let container = r#"<container xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
<rootfiles><rootfile full-path="book.opf"/></rootfiles></container>"#;
    let files = [
        ("META-INF/container.xml", container),
        ("book.opf", &package),
        (chapter, page),
    ];
    fs::write(
        &epub,
        ryn_fixtures::structure::archive(
            files
                .map(|(name, text)| (name.to_owned(), text.as_bytes().to_vec()))
                .into(),
        ),
    )
    .expect("a book");
    let out = dir.join("out");
    readwyn::render_book(&epub, &out).expect("the reader lays out the book");
    out
}

#[cfg(unix)]
#[test]
fn a_book_whose_chapter_fails_is_an_error_and_keeps_no_old_picture() {
    let dir = tempfile::tempdir().expect("a folder");
    let out = laid_out(
        dir.path(),
        "c.xhtml",
        r#"<html xmlns="http://www.w3.org/1999/xhtml"><body><p>Text.</p></body></html>"#,
    );
    let old = ["000.browser.png", "000.browser.json"].map(|name| out.join(name));
    for file in &old {
        fs::write(file, "an earlier run").expect("a file");
    }
    let mut child = Command::new("true").spawn().expect("a process");
    child.wait().expect("the process ends");
    let mut dead = Chrome {
        child,
        commands: std::io::pipe().expect("a pipe").1,
        answers: channel().1,
        events: Vec::new(),
        next: 0,
        session: String::new(),
        profile: dir.path().join("profile"),
    };
    let error = render_book(&mut dead, &out, "").expect_err("Chrome is dead");
    assert!(error.contains("000"), "{error}");
    assert!(!old.iter().any(|file| file.exists()));
}

#[test]
#[ignore = "on request, a browser: runs headless Chrome; cargo test -p ryn-book-styles -- --ignored"]
fn an_xhtml_chapter_with_the_name_of_an_html_file_is_read_as_xhtml() {
    let _one = ONE_CHROME.lock().unwrap_or_else(PoisonError::into_inner);
    let dir = tempfile::tempdir().expect("a folder");
    let out = laid_out(
        dir.path(),
        "c.html",
        r#"<?xml version="1.0" encoding="utf-8"?>
<html xmlns="http://www.w3.org/1999/xhtml"><body>
<div style="text-align: center"/><p>Plain</p></body></html>"#,
    );
    let mut chrome = Chrome::start().expect("Chrome starts");
    render_book(&mut chrome, &out, &script(&user_css(&fonts()))).expect("the book renders");
    let record: Page = serde_json::from_str(
        &fs::read_to_string(out.join("000.browser.json")).expect("the record"),
    )
    .expect("a record");
    let paragraph = record.elements.iter().find(|e| e.tag == "p").expect("p");
    assert_eq!((paragraph.p, paragraph.align.as_str()), (0, "start"));
    let mut files: Vec<_> = fs::read_dir(out.join("epub"))
        .expect("the book")
        .map(|entry| entry.expect("an entry").file_name())
        .collect();
    files.sort();
    assert_eq!(files, ["META-INF", "book.opf", "c.html"]);
}
