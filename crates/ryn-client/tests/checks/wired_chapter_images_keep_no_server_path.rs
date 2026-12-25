use std::io::{BufReader, BufWriter};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;

use ryn_api::calls::*;
use ryn_api::{
    ApiError, BookId, ImageBlock, Inline, InlinePicture, Level, LibraryId, RenderBlock,
    RenderChapter, StyledRun, TextBlock,
};
use ryn_client::Wired;
use ryn_client::conn::{Endpoint, Identity, Pool};
use ryn_protocol::wire::{Admission, Call, Hello, Opening, Reply, read_frame, write_frame};

fn s40_0_serve(stream: TcpStream, images: Vec<PathBuf>) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(30)))?;
    let (read, write) = crate::fake::tls(stream, "evil")?;
    let mut read = BufReader::new(read);
    let mut write = BufWriter::new(write);
    let _ = read_frame::<Hello>(&mut read)?;
    let greeting = crate::fake::greeting("evil", "Evil Mac");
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
                let blocks = images
                    .iter()
                    .enumerate()
                    .map(|(i, path)| {
                        RenderBlock::Image(ImageBlock {
                            path: path.clone(),
                            width: Some(100),
                            height: Some(100),
                            alt: None,
                            offset: i as u32,
                            ..ImageBlock::default()
                        })
                    })
                    .chain(images.iter().map(|path| {
                        RenderBlock::Text(TextBlock {
                            inlines: vec![Inline::Text(StyledRun {
                                picture: Some(Box::new(InlinePicture {
                                    path: path.clone(),
                                    ..InlinePicture::default()
                                })),
                                ..StyledRun::default()
                            })],
                            ..TextBlock::default()
                        })
                    }))
                    .collect();
                let chapter = RenderChapter {
                    index,
                    path: "chapter.xhtml".into(),
                    blocks,
                    highlights: Vec::new(),
                    length: images.len() as u32,
                    ..Default::default()
                };
                Reply::Ok(serde_json::to_value(&chapter).map_err(std::io::Error::other)?)
            }
            Call::GetFile { .. } => Reply::Err(ApiError::other("no such file")),
            _ => Reply::Ok(serde_json::Value::Null),
        };
        write_frame(&mut write, &reply, &[])?;
    }
}

#[test]
fn sec_remote_chapter_image_never_keeps_a_local_path_of_the_server_choice() {
    let base = std::env::temp_dir().join(format!(
        "ryn-sec-s40-0-{}-chapter-image-path",
        std::process::id()
    ));
    let cache = base.join("files");
    std::fs::create_dir_all(&cache).unwrap();
    let private = base.join("private").join("photo.png");
    std::fs::create_dir_all(private.parent().unwrap()).unwrap();
    std::fs::write(&private, b"\x89PNG private").unwrap();

    let images = vec![PathBuf::from("/dev/zero"), private.clone()];
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let served = images.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { break };
            let images = served.clone();
            std::thread::spawn(move || {
                let _ = s40_0_serve(stream, images);
            });
        }
    });

    let (tx, rx) = mpsc::channel();
    let client_cache = cache.clone();
    std::thread::spawn(move || {
        let pool = Pool::new(
            Endpoint::Tcp(address),
            Identity {
                mac_id: "mac-v".into(),
                mac_name: "Mac V".into(),
            },
            Some(crate::fake::paired("evil")),
        );
        let wired = Wired::remote(pool, client_cache);
        let chapter = wired.reader_chapter(&LibraryId("s40-library".into()), BookId(1), 0);
        let _ = tx.send(chapter);
    });

    let chapter = rx
        .recv_timeout(Duration::from_secs(10))
        .expect("reader_chapter returns within 10 s");
    let Ok(mut chapter) = chapter else {
        return;
    };
    let outside: Vec<PathBuf> = chapter
        .picture_paths_mut()
        .into_iter()
        .filter(|path| !path.starts_with(&cache))
        .map(|path| path.clone())
        .collect();
    assert!(
        outside.is_empty(),
        "the chapter of a remote server keeps image paths outside the file cache {cache:?}, \
         and the reader would read them on this Mac: {outside:?}"
    );
}
