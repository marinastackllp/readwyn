//! Measures the size of the covers that a fetch stores: the tallest cover of Open Library
//! and Google Books, capped at `MAX_COVER_SIDE` (`docs/storage.md`, "Covers").
//!
//! `cargo run --release -p ryn-metadata --example cover_sizes -- CORPUS` asks the sources
//! about each title of `CORPUS/manifest.json`, with the title and the first author of the
//! book file. CORPUS is the folder `corpus` of the private files:
//! `"$(tools/private-files path)/corpus"`. It sends at most 1 request per second to any
//! host, and names the app in the `User-Agent` header. `GOOGLE_BOOKS_API_KEY` is optional.
//! It prints one line per book, then the mean and the median size of a stored cover.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use ryn_http::{HttpClient, HttpError, Request, Response, UreqClient};
use ryn_metadata::{GoogleBooksSource, LookupQuery, MetadataSource, OpenLibrarySource};

struct OnePerSecond {
    inner: UreqClient,
    last: Mutex<Option<Instant>>,
}

impl HttpClient for OnePerSecond {
    fn send(&self, request: &Request) -> Result<Response, HttpError> {
        let mut last = self.last.lock().unwrap();
        if let Some(at) = *last {
            let next = at + Duration::from_secs(1);
            if next > Instant::now() {
                std::thread::sleep(next - Instant::now());
            }
        }
        *last = Some(Instant::now());
        drop(last);
        self.inner.send(request)
    }
}

fn main() {
    let Some(corpus) = std::env::args().nth(1).map(PathBuf::from) else {
        eprintln!("usage: cover_sizes CORPUS (the folder `corpus` of the private files)");
        std::process::exit(2);
    };
    let manifest: serde_json::Value =
        serde_json::from_slice(&std::fs::read(corpus.join("manifest.json")).unwrap()).unwrap();
    let http: Arc<dyn HttpClient> = Arc::new(OnePerSecond {
        inner: UreqClient::default(),
        last: Mutex::new(None),
    });
    let key = std::env::var("GOOGLE_BOOKS_API_KEY").ok();
    let sources: Vec<Arc<dyn MetadataSource>> = vec![
        Arc::new(OpenLibrarySource::new(http.clone())),
        Arc::new(GoogleBooksSource::new(http.clone(), key)),
    ];
    let mut seen = Vec::new();
    let mut sizes: Vec<(usize, u32, u32)> = Vec::new();
    for entry in manifest.as_array().unwrap() {
        let title = entry["title"].as_str().unwrap_or_default().to_owned();
        if title.is_empty() || seen.contains(&title) {
            continue;
        }
        seen.push(title.clone());
        let file = corpus.join(entry["file"].as_str().unwrap_or_default());
        let query = LookupQuery {
            title: title.clone(),
            authors: first_author(&file).into_iter().collect(),
            ..LookupQuery::default()
        };
        match ryn_metadata::fetch_all(&sources, http.as_ref(), &query) {
            Ok((merged, errors)) => match merged.cover {
                Some(cover) => {
                    println!(
                        "{title}\t{}\t{} x {}\t{} bytes",
                        merged.field_sources.get("cover").map_or("", String::as_str),
                        cover.width,
                        cover.height,
                        cover.bytes.len()
                    );
                    sizes.push((cover.bytes.len(), cover.width, cover.height));
                }
                None => println!("{title}\tno cover\t{}", errors.join("; ")),
            },
            Err(error) => println!("{title}\terror\t{error}"),
        }
    }
    if sizes.is_empty() {
        println!("no covers");
        return;
    }
    let mut bytes: Vec<usize> = sizes.iter().map(|s| s.0).collect();
    bytes.sort_unstable();
    let mean = bytes.iter().sum::<usize>() as f64 / bytes.len() as f64;
    let capped = sizes.iter().filter(|s| s.1.max(s.2) == 1200).count();
    println!(
        "covers: {} of {} titles; at the cap: {capped}; mean {:.0} KB; median {:.0} KB; \
         smallest {:.0} KB; largest {:.0} KB; 1,200 books: {:.0} MB; 10,000 books: {:.0} MB",
        sizes.len(),
        seen.len(),
        mean / 1000.0,
        bytes[bytes.len() / 2] as f64 / 1000.0,
        bytes[0] as f64 / 1000.0,
        bytes[bytes.len() - 1] as f64 / 1000.0,
        mean * 1200.0 / 1e6,
        mean * 10_000.0 / 1e6,
    );
}

fn first_author(file: &Path) -> Option<String> {
    let format = ryn_formats::detect_format(file)?;
    let metadata = ryn_formats::read_metadata(file, format).ok()?;
    metadata.authors.into_iter().next()
}
