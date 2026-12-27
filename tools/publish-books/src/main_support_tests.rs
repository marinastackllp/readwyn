use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use parking_lot::Mutex;
use ryn_fixtures::books::{BookSpec, cover_jpeg_sized, epub};
use ryn_http::{HttpClient, HttpError, Method, Request, Response};
use serde_json::json;

use crate::layout::Layout;

pub fn sample(n: u8, title: &str) -> BookSpec {
    BookSpec {
        subtitle: Some(format!("Sample {n}")),
        translators: vec!["Tom Sample".to_owned()],
        identifier: Some(format!("urn:uuid:0000000{n}-0000-4000-8000-00000000000A")),
        language: "en-GB".to_owned(),
        description: Some("A ferry waits at the pier. Nobody comes.".to_owned()),
        date: Some("1880-01-01".to_owned()),
        subjects: vec!["Adventure".to_owned(), "Sea stories".to_owned()],
        cover: Some(cover_jpeg_sized([n, 40, 80], [200, n, 10], 600, 900)),
        ..BookSpec::new(title, "Ada Sample")
    }
}

pub struct Folder {
    pub dir: tempfile::TempDir,
}

impl Folder {
    pub fn new() -> Folder {
        Folder {
            dir: tempfile::tempdir().unwrap(),
        }
    }

    pub fn out(&self) -> PathBuf {
        self.dir.path().join("out")
    }

    pub fn book(&self, name: &str, spec: &BookSpec) -> PathBuf {
        self.file(name, &epub(spec))
    }

    pub fn file(&self, name: &str, bytes: &[u8]) -> PathBuf {
        let path = self.dir.path().join(name);
        std::fs::write(&path, bytes).unwrap();
        path
    }

    pub fn list(&self, books: &[PathBuf]) -> PathBuf {
        let lines: String = books
            .iter()
            .map(|book| format!("{}\n", book.display()))
            .collect();
        self.file("list.txt", lines.as_bytes())
    }

    pub fn build(&self, books: &[PathBuf]) -> Result<Vec<ryn_api::BookEntry>, String> {
        let layout = Layout::of_the_app().unwrap();
        crate::build::build(&layout, &self.list(books), &self.out()).map_err(|e| e.to_string())
    }
}

/// Each file below `folder` with its content, by its path with `/`.
pub fn tree(folder: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut files = BTreeMap::new();
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_str().unwrap().to_owned();
        if path.is_dir() {
            for (below, bytes) in tree(&path) {
                files.insert(format!("{name}/{below}"), bytes);
            }
        } else {
            files.insert(name, std::fs::read(&path).unwrap());
        }
    }
    files
}

pub const ACCOUNT: &str = "account-1";
pub const TOKEN: &str = "secret-token-1";
const DOWNLOADS: &str = "https://downloads.readwyn.com/";

#[derive(Clone)]
pub struct Stored {
    pub bytes: Vec<u8>,
    pub content_type: String,
    pub cache_control: String,
}

/// The API of Cloudflare and the download server over one bucket.
#[derive(Default)]
pub struct FakeServer {
    pub objects: Mutex<BTreeMap<String, Stored>>,
    pub requests: Mutex<Vec<Request>>,
    /// The download server gives other bytes for these keys.
    pub wrong: Mutex<Vec<String>>,
    /// The API says that it stored an object with one of these keys, but it did not.
    pub lost: Mutex<Vec<String>>,
    /// The next answers of the download server.
    pub next_downloads: Mutex<Vec<Response>>,
    /// The next answers of the API.
    pub next_api: Mutex<Vec<Response>>,
    /// The objects on one page of the API. 0 is no limit.
    pub page: usize,
}

impl FakeServer {
    pub fn store(&self, key: &str, bytes: &[u8]) {
        let stored = Stored {
            bytes: bytes.to_vec(),
            content_type: "application/json".to_owned(),
            cache_control: String::new(),
        };
        self.objects.lock().insert(key.to_owned(), stored);
    }

    pub fn keys_of(&self, method: Method) -> Vec<String> {
        self.requests
            .lock()
            .iter()
            .filter(|request| request.method == method)
            .map(|request| match request.url.strip_prefix(DOWNLOADS) {
                Some(key) => format!("web {key}"),
                None => format!("api {}", key_of(&request.url)),
            })
            .collect()
    }

    fn api(&self, request: &Request) -> Response {
        let bearer = format!("Bearer {TOKEN}");
        if request.header_value("Authorization") != Some(&bearer) {
            return Response::new(403, r#"{"success":false,"errors":[{"message":"no"}]}"#);
        }
        if let Some(answer) = pop(&self.next_api) {
            return answer;
        }
        let key = key_of(&request.url);
        let mut objects = self.objects.lock();
        match request.method {
            Method::Put => {
                let header = |name| request.header_value(name).unwrap_or_default().to_owned();
                let stored = Stored {
                    bytes: request.body.clone(),
                    content_type: header("Content-Type"),
                    cache_control: header("Cache-Control"),
                };
                if !self.lost.lock().contains(&key) {
                    objects.insert(key, stored);
                }
                Response::ok(r#"{"success":true,"result":{}}"#)
            }
            Method::Get if key.is_empty() => {
                let query: BTreeMap<String, String> = request.query().into_iter().collect();
                let after = query.get("cursor").cloned().unwrap_or_default();
                let mut found = objects
                    .iter()
                    .filter(|(key, _)| key.starts_with(&query["prefix"]) && **key > after)
                    .map(|(key, stored)| {
                        json!({"key": key, "size": stored.bytes.len(), "etag": "x",
                            "http_metadata": {"contentType": stored.content_type}})
                    })
                    .collect::<Vec<_>>();
                let mut info = json!({"per_page": 1000});
                if self.page > 0 && found.len() > self.page {
                    found.truncate(self.page);
                    info["is_truncated"] = json!(true);
                    info["cursor"] = found[self.page - 1]["key"].clone();
                }
                let answer = json!({"success": true, "result": found, "result_info": info});
                Response::ok(answer.to_string())
            }
            Method::Get => match objects.get(&key) {
                Some(stored) => Response::ok(stored.bytes.clone()),
                None => Response::new(404, "{}"),
            },
            _ => Response::new(405, "{}"),
        }
    }

    fn web(&self, request: &Request, key: &str) -> Response {
        assert_eq!(
            request.header_value("Authorization"),
            None,
            "the download server gets the token"
        );
        if let Some(answer) = pop(&self.next_downloads) {
            return answer;
        }
        match self.objects.lock().get(key) {
            Some(_) if self.wrong.lock().iter().any(|wrong| wrong == key) => {
                Response::ok("another file")
            }
            Some(stored) => Response::ok(stored.bytes.clone()),
            None => Response::new(404, "no object"),
        }
    }
}

fn pop(answers: &Mutex<Vec<Response>>) -> Option<Response> {
    let mut answers = answers.lock();
    (!answers.is_empty()).then(|| answers.remove(0))
}

fn key_of(url: &str) -> String {
    let objects = format!(
        "https://api.cloudflare.com/client/v4/accounts/{ACCOUNT}/r2/buckets/readwyn-downloads/objects"
    );
    let rest = url
        .strip_prefix(&objects)
        .unwrap_or_else(|| panic!("a request to another place: {url}"));
    rest.split('?')
        .next()
        .unwrap()
        .trim_start_matches('/')
        .to_owned()
}

impl HttpClient for FakeServer {
    fn send(&self, request: &Request) -> Result<Response, HttpError> {
        self.requests.lock().push(request.clone());
        Ok(match request.url.strip_prefix(DOWNLOADS) {
            Some(key) => self.web(request, key),
            None => self.api(request),
        })
    }
}
