#![no_main]

use std::sync::Arc;

use libfuzzer_sys::fuzz_target;
use ryn_api::calls::*;
use ryn_api::{LibraryId, ReaderApp, Timestamp};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_fixtures::books::{self, BookSpec};
use ryn_parse::percent;
use ryn_server::opds::catalogue::Catalogue;
use ryn_server::opds::http::read_request;

// The target reads the requests with `http::read_request`, as the server does, and
// answers each over one library with two books. The library lives in one folder of the
// temporary folder for each process, which the target never deletes.
//
// If the first byte is odd, the target puts "GET /opds/<library>" before the rest of the
// bytes, so that the fuzzer reaches the feeds of the library without the random ID of
// the library.

struct Env {
    core: Core,
    library: LibraryId,
    app: ReaderApp,
}

fn setup() -> Option<Env> {
    let home = std::env::temp_dir().join(format!("opds_catalogue_answer-{}", std::process::id()));
    let paths = Paths::for_home(&home);
    let core = Core::new(
        paths,
        Services {
            clock: Arc::new(ryn_store::SystemClock),
            secrets: Arc::new(MemorySecrets::default()),
            http: Arc::new(ryn_http::FakeHttp::new()),
            metadata_sources: Vec::new(),
            sync_services: Vec::new(),
            dictionaries: ryn_dict::Dictionaries::default(),
            speaker: Arc::new(ryn_speech::Silent),
        },
    )
    .ok()?;
    let library = match core.libraries().ok()?.first() {
        Some(library) => library.id.clone(),
        None => core.create_library("Fuzz").ok()?.id,
    };
    if core
        .catalogue_count(&library, &ryn_api::Filter::default())
        .ok()?
        == 0
    {
        let incoming = home.join("incoming");
        std::fs::create_dir_all(&incoming).ok()?;
        let mut first = BookSpec::new("Middlemarch", "George Eliot");
        first.description = Some(
            "<div class=\"x\"><p>A <b>study</b> of <a href=\"y\">provincial</a> life.<br>\
             <script>alert(1)</script></p></div>"
                .to_owned(),
        );
        first.series = Some(("Novels".to_owned(), 2.5));
        first.isbn = Some("9780141439549".to_owned());
        first.subjects = vec!["Fiction".to_owned()];
        first.publisher = Some("Penguin & Sons".to_owned());
        first.date = Some("1871-12-01".to_owned());
        first.cover = Some(books::cover_jpeg([200, 40, 40], [40, 10, 10]));
        let mut second = BookSpec::new("AC/DC: <Live> & \"Loud\"", "Ångström, Ä.");
        second.description = Some("Line one.\n\nLine & two.".to_owned());
        let mut files = Vec::new();
        for (n, spec) in [first, second].iter().enumerate() {
            let path = incoming.join(format!("{n}.epub"));
            std::fs::write(&path, books::epub(spec)).ok()?;
            files.push(path);
        }
        let _ = core.add_books(&library, &files);
    }
    Some(Env {
        core,
        library,
        app: ReaderApp {
            id: "fuzz".to_owned(),
            name: "Fuzz reader".to_owned(),
            user: "fuzz-reader".to_owned(),
            added_at: Timestamp(0),
            last_connected: None,
            currently_reading: true,
        },
    })
}

thread_local! {
    static ENV: Option<Env> = setup();
}

fuzz_target!(|data: &[u8]| {
    ENV.with(|env| {
        let Some(env) = env else {
            return;
        };
        let Some((&mode, rest)) = data.split_first() else {
            return;
        };
        let bytes = if mode & 1 == 1 {
            let mut bytes = format!("GET /opds/{}", percent::encode(&env.library.0)).into_bytes();
            bytes.extend_from_slice(rest);
            bytes
        } else {
            rest.to_vec()
        };
        let mut input: &[u8] = &bytes;
        for _ in 0..8 {
            let Ok(request) = read_request(&mut input) else {
                break;
            };
            let response = Catalogue {
                core: &env.core,
                server_id: "fuzz-server",
                name: "Fuzz Mac",
                app: &env.app,
                now: Timestamp(1_800_000_000_000),
            }
            .answer(&request);
            let mut out = Vec::new();
            let _ = response.write(&mut out, request.method == "HEAD", request.close);
        }
    });
});
