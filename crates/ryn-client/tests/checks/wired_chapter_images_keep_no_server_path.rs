use std::path::{Path, PathBuf};

use ryn_api::calls::*;
use ryn_api::{
    ApiError, BookId, ImageBlock, Inline, InlinePicture, LibraryId, RenderBlock, RenderChapter,
    StyledRun, TextBlock,
};
use ryn_protocol::wire::Call;

use crate::fake::{Answer, Fake};

const PICTURE_OF_THE_BOOK: &str = "/server/library/images/map.png";

fn block(path: &Path) -> RenderBlock {
    RenderBlock::Image(ImageBlock {
        path: path.to_owned(),
        ..ImageBlock::default()
    })
}

fn in_a_line(path: &Path) -> RenderBlock {
    let picture = InlinePicture {
        path: path.to_owned(),
        ..InlinePicture::default()
    };
    let run = StyledRun {
        picture: Some(Box::new(picture)),
        ..StyledRun::default()
    };
    RenderBlock::Text(TextBlock {
        inlines: vec![Inline::Text(run)],
        ..TextBlock::default()
    })
}

#[test]
fn sec_remote_chapter_image_never_keeps_a_local_path_of_the_server_choice() {
    let dir = tempfile::tempdir().unwrap();
    let private = dir.path().join("photo.png");
    std::fs::write(&private, b"\x89PNG private").unwrap();
    let images: [PathBuf; 3] = [PICTURE_OF_THE_BOOK.into(), "/dev/zero".into(), private];
    let server = Fake::hostile(move |call| match call {
        Call::GetFile { path } if path.as_os_str() == PICTURE_OF_THE_BOOK => Answer::File(b"map"),
        Call::GetFile { .. } => Answer::Fault(ApiError::other("no such file")),
        _ => Answer::of(&RenderChapter {
            path: "chapter.xhtml".into(),
            blocks: images
                .iter()
                .flat_map(|i| [block(i), in_a_line(i)])
                .collect(),
            ..RenderChapter::default()
        }),
    });
    let cache = dir.path().join("files");
    let wired = server.wired(cache.clone());
    let library = LibraryId("library".into());
    let mut chapter = wired.reader_chapter(&library, BookId(1), 0).unwrap();

    let paths = chapter.picture_paths_mut();
    assert!(
        paths.iter().all(|path| path.starts_with(&cache)),
        "{paths:?}"
    );
    let read: Vec<Option<Vec<u8>>> = paths.iter().map(|path| std::fs::read(path).ok()).collect();
    let map = Some(b"map".to_vec());
    assert_eq!(read, [map.clone(), map, None, None, None, None]);
}
