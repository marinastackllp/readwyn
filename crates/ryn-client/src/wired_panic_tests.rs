use std::net::{TcpListener, TcpStream};
use std::sync::mpsc;
use std::time::Duration;

use ryn_protocol::wire::{Admission, Hello, Opening, Reply, read_frame, write_frame};

use super::*;
use crate::conn::{Endpoint, Identity, fake};

fn run(text: &str, start: u32) -> TextBlock {
    TextBlock {
        inlines: vec![Inline::Text(StyledRun {
            text: text.into(),
            start,
            style: RunStyle::default(),
            link: None,
            ..Default::default()
        })],
        ..TextBlock::default()
    }
}

/// Chapter 0 has a run whose last character is past `u32::MAX`, chapter 1 has such a run
/// in a table cell, and the run of chapter 2 ends at `u32::MAX`.
fn chapter(index: u32) -> RenderChapter {
    let block = match index {
        0 => RenderBlock::Text(run("abc", u32::MAX - 1)),
        1 => RenderBlock::Table {
            headers: Vec::new(),
            rows: vec![vec![vec![run("a", u32::MAX)]]],
            style: ryn_api::TableStyle::default(),
        },
        _ => RenderBlock::Text(run("ab", u32::MAX - 2)),
    };
    RenderChapter {
        index,
        path: "c.xhtml".into(),
        blocks: vec![block],
        highlights: Vec::new(),
        length: u32::MAX,
        ..Default::default()
    }
}

/// Serves one connection as a paired server that answers each `ReaderChapter` with
/// [`chapter`].
fn serve(stream: TcpStream) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(30)))?;
    let (mut read, mut write) = fake::tls(stream, "a")?;
    let _ = read_frame::<Hello>(&mut read)?;
    let greeting = fake::greeting("a", "Mac A");
    write_frame(&mut write, &greeting, &[])?;
    let _ = read_frame::<Opening>(&mut read)?;
    write_frame(
        &mut write,
        &Admission::Welcome {
            level: Level::Admin,
        },
        &[],
    )?;
    loop {
        let (call, _) = read_frame::<Call>(&mut read)?;
        let reply = match call {
            Call::ReaderChapter { index, .. } => {
                Reply::Ok(serde_json::to_value(chapter(index)).map_err(std::io::Error::other)?)
            }
            _ => Reply::Ok(serde_json::Value::Null),
        };
        write_frame(&mut write, &reply, &[])?;
    }
}

#[test]
fn a_chapter_with_a_run_past_the_last_offset_is_refused() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { break };
            std::thread::spawn(move || {
                let _ = serve(stream);
            });
        }
    });
    let cache = tempfile::tempdir().unwrap();
    let files = cache.path().to_owned();
    let (send, receive) = mpsc::channel();
    std::thread::spawn(move || {
        let pool = Pool::new(
            Endpoint::Tcp(address),
            Identity {
                mac_id: "b".into(),
                mac_name: "Mac B".into(),
            },
            Some(fake::paired("a")),
        );
        let wired = Wired::remote(pool, files);
        let library = LibraryId("l".into());
        let chapters: Vec<ApiResult<RenderChapter>> = (0..3)
            .map(|index| wired.reader_chapter(&library, BookId(1), index))
            .collect();
        let _ = send.send(chapters);
    });
    let chapters = receive
        .recv_timeout(Duration::from_secs(10))
        .expect("the calls return within 10 s");
    // The layout of the reader adds the index of each character to the start of its run:
    // a run past `u32::MAX` would overflow there (`reader/layout.rs`).
    assert!(
        chapters[0].is_err(),
        "a text run past the last offset comes through: {:?}",
        chapters[0]
    );
    assert!(
        chapters[1].is_err(),
        "a table run past the last offset comes through: {:?}",
        chapters[1]
    );
    assert_eq!(chapters[2].as_ref().ok(), Some(&chapter(2)));
}
