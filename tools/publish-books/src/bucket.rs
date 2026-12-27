//! The objects of the R2 bucket over the API of Cloudflare.

use std::collections::BTreeMap;
use std::time::Duration;

use ryn_http::{HttpClient, Method, PaceClock, Request, Response};
use ryn_parse::percent;
use serde_json::Value;

use crate::access::Access;

const API: &str = "https://api.cloudflare.com/client/v4";
const BUCKET: &str = "readwyn-downloads";

pub const TRIES: u32 = 4;
/// The rate limit of the download server counts the requests of 10 seconds.
pub const PAUSE: Duration = Duration::from_secs(10);

/// 100,000 objects. A server that always gives another page must not hold the program.
const MAX_PAGES: usize = 100;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Object {
    pub size: u64,
    pub content_type: String,
}

pub struct Bucket<'a> {
    http: &'a dyn HttpClient,
    clock: &'a dyn PaceClock,
    access: Access,
}

pub fn is_temporary(status: u16) -> bool {
    status == 429 || status >= 500
}

impl<'a> Bucket<'a> {
    pub fn new(http: &'a dyn HttpClient, clock: &'a dyn PaceClock, access: Access) -> Bucket<'a> {
        Bucket {
            http,
            clock,
            access,
        }
    }

    fn objects(&self) -> String {
        format!(
            "{API}/accounts/{}/r2/buckets/{BUCKET}/objects",
            self.access.account
        )
    }

    fn send(&self, what: &str, request: Request) -> Result<Response, String> {
        let request = request
            .header("Authorization", &format!("Bearer {}", self.access.token))
            .no_redirects();
        let mut tries = 1;
        loop {
            let fault = match self.http.send(&request) {
                Ok(response) if response.is_success() => return Ok(response),
                Ok(response) => {
                    let fault =
                        format!("HTTP {}{}", response.status, self.messages(&response.body));
                    if !is_temporary(response.status) {
                        return Err(self.failed(what, &fault));
                    }
                    fault
                }
                Err(e) => e.to_string(),
            };
            if tries == TRIES {
                return Err(self.failed(what, &fault));
            }
            tries += 1;
            self.clock.sleep(PAUSE);
        }
    }

    fn failed(&self, what: &str, fault: &str) -> String {
        self.access
            .hidden_in(&format!("the API of Cloudflare: {what}: {fault}"))
    }

    fn answer(&self, what: &str, response: &Response) -> Result<Value, String> {
        let answer: Value = serde_json::from_slice(&response.body)
            .map_err(|_| self.failed(what, "the answer is not JSON"))?;
        if answer["success"] == Value::Bool(true) {
            Ok(answer)
        } else {
            Err(self.failed(
                what,
                &format!("no success{}", self.messages(&response.body)),
            ))
        }
    }

    pub fn list(&self, prefix: &str) -> Result<BTreeMap<String, Object>, String> {
        let what = format!("the list of {prefix}");
        let bad = || self.failed(&what, "the answer has another form");
        let mut objects = BTreeMap::new();
        let mut cursor: Option<String> = None;
        for _ in 0..MAX_PAGES {
            let mut url = format!(
                "{}?per_page=1000&prefix={}",
                self.objects(),
                percent::encode(prefix)
            );
            if let Some(cursor) = &cursor {
                url.push_str(&format!("&cursor={}", percent::encode(cursor)));
            }
            let response = self.send(&what, Request::get(url))?;
            let answer = self.answer(&what, &response)?;
            for object in answer["result"].as_array().ok_or_else(bad)? {
                let key = object["key"].as_str().ok_or_else(bad)?;
                let content_type = object["http_metadata"]["contentType"].as_str();
                let found = Object {
                    size: object["size"].as_u64().ok_or_else(bad)?,
                    content_type: content_type.unwrap_or_default().to_owned(),
                };
                objects.insert(key.to_owned(), found);
            }
            let info = &answer["result_info"];
            // A list with only a part of the objects would upload the others again.
            if info["is_truncated"] != Value::Bool(true) {
                return Ok(objects);
            }
            cursor = Some(info["cursor"].as_str().ok_or_else(bad)?.to_owned());
        }
        Err(self.failed(&what, "it has too many pages"))
    }

    pub fn get(&self, key: &str, limit: u64) -> Result<Option<Vec<u8>>, String> {
        // The API documents no status for an object that does not exist.
        if !self.list(key)?.contains_key(key) {
            return Ok(None);
        }
        let request = Request::get(format!("{}/{key}", self.objects())).limit(limit);
        Ok(Some(self.send(key, request)?.body))
    }

    pub fn put(
        &self,
        key: &str,
        bytes: Vec<u8>,
        content_type: &str,
        cache_control: &str,
    ) -> Result<(), String> {
        let request = Request::new(Method::Put, format!("{}/{key}", self.objects()))
            .header("Content-Type", content_type)
            .header("Cache-Control", cache_control)
            .body(bytes);
        let response = self.send(key, request)?;
        self.answer(key, &response).map(|_| ())
    }

    fn messages(&self, body: &[u8]) -> String {
        let answer: Value = serde_json::from_slice(body).unwrap_or_default();
        let errors = answer["errors"].as_array().map_or(&[][..], Vec::as_slice);
        errors
            .iter()
            .filter_map(|error| error["message"].as_str())
            .filter_map(ryn_parse::clean::clean_value)
            // Before the cut: a part of the token would stay.
            .map(|message| self.access.hidden_in(&message))
            .map(|message| format!(", {}", ryn_parse::cut::cut_text(&message, 300)))
            .collect()
    }
}

#[cfg(test)]
#[path = "bucket_tests.rs"]
mod tests;
