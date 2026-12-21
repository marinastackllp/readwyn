//! A pinned download follows a redirect only to its own host and its storage hosts
//! (`docs/security.md`, "Outbound connections").

use ryn_http::{FakeHttp, Method, Redirects, Response};

use super::*;

#[test]
fn sec_a_pinned_download_keeps_its_redirects_on_its_hosts() {
    let dir = tempfile::tempdir().expect("dir");
    let body = b"the data";
    let http = FakeHttp::new();
    http.on(Method::Get, "https://", Response::ok(body.to_vec()));
    let files = [
        Wanted {
            name: "a.bin".to_owned(),
            url: "https://downloads.readwyn.com/icons/a".to_owned(),
            size: body.len() as u64,
            sha256: ryn_hash::sha256_hex(body),
        },
        Wanted {
            name: "b.bin".to_owned(),
            url: "https://huggingface.co/x/resolve/y/b".to_owned(),
            size: body.len() as u64,
            sha256: ryn_hash::sha256_hex(body),
        },
    ];
    let job = Job {
        stop: Arc::new(AtomicBool::new(false)),
        state: Arc::new(Mutex::new(DictionaryState::NotDownloaded)),
    };
    let words = Words {
        gone: || "gone",
        what: "file",
        levels: 1,
    };
    assert_eq!(
        download(&http, &files, dir.path(), &job, &words),
        Ok(End::Done)
    );
    let redirects: Vec<Redirects> = http.requests().into_iter().map(|r| r.redirects).collect();
    assert_eq!(
        redirects,
        [
            Redirects::Within(Vec::new()),
            Redirects::Within(vec![".hf.co".to_owned(), ".huggingface.co".to_owned()]),
        ]
    );
}

#[test]
fn sec_a_release_file_of_github_may_go_to_the_storage_hosts_of_github_only() {
    assert_eq!(
        storage_hosts(
            "https://github.com/globalwordnet/english-wordnet/releases/download/2026-edition/english-wordnet-2026.xml.gz"
        ),
        [
            "release-assets.githubusercontent.com",
            "objects.githubusercontent.com"
        ]
    );
    assert!(storage_hosts("https://github.com/globalwordnet/english-wordnet").is_empty());
    assert!(storage_hosts("https://en-word.net/downloads/english-wordnet-2026.xml.gz").is_empty());
}
