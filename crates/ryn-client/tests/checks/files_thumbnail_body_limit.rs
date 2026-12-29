use std::path::PathBuf;

use ryn_client::files::FileCache;

use crate::fake::{Answer, Fake, before_the_client_gives_up};

const BODY: u64 = 4 << 30;

#[test]
fn sec_thumbnail_fetch_refuses_a_body_of_4_gib() {
    let dir = tempfile::tempdir().unwrap();
    let server = Fake::hostile(|_| Answer::HeaderOfBody(BODY));
    let (pool, files) = (server.pool(), FileCache::new(dir.path().join("files")));
    let thumb = before_the_client_gives_up(move || {
        let mut thumb = Some(PathBuf::from("/server/thumbs/ab/abcdef0123456789.jpg"));
        files.localize(&pool, vec![&mut thumb]);
        thumb
    });
    assert_eq!(thumb, Some(None), "the client waits for the body");
    assert_eq!(server.count(|_| true), 1);
}
