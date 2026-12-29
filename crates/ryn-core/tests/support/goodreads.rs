//! A later answer for an address replaces an earlier one.
use ryn_api::calls::*;
use ryn_api::{ApiResult, LibraryId, ServiceSyncReport};
use ryn_core::Core;
use ryn_http::{Method, Response};

use super::Env;

pub const GR: &str = "https://www.goodreads.com";

pub const USER: u64 = 4242;

impl Env {
    pub fn on_goodreads(&self) {
        self.http.on(
            Method::Get,
            &format!("{GR}/oauth/request_token"),
            Response::ok("oauth_token=req-token&oauth_token_secret=req-secret"),
        );
        self.goodreads_user(USER, "user-token");
        self.goodreads_has(&[]);
        for (method, path, answer) in [
            (
                Method::Post,
                "/shelf/add_to_shelf.xml",
                Response::new(201, "<shelf/>"),
            ),
            (Method::Put, "/review/", Response::ok("<review/>")),
            (
                Method::Post,
                "/review.xml",
                Response::new(201, "<review><id>901</id></review>"),
            ),
            (
                Method::Post,
                "/user_status.xml",
                Response::new(201, "<user_status/>"),
            ),
        ] {
            self.http.on(method, &format!("{GR}{path}"), answer);
        }
    }

    pub fn goodreads_user(&self, user: u64, token: &str) {
        self.http.on(
            Method::Post,
            &format!("{GR}/oauth/access_token"),
            Response::ok(format!(
                "oauth_token={token}&oauth_token_secret=user-secret"
            )),
        );
        self.http.on(
            Method::Get,
            &format!("{GR}/api/auth_user"),
            Response::ok(format!(
                "<?xml version=\"1.0\"?><GoodreadsResponse><user id=\"{user}\"><name>R</name>\
                 </user></GoodreadsResponse>"
            )),
        );
    }

    pub fn goodreads_has(&self, reviews: &[String]) {
        self.goodreads_user_has(USER, reviews);
    }

    pub fn goodreads_user_has(&self, user: u64, reviews: &[String]) {
        let count = reviews.len();
        self.http.on(
            Method::Get,
            &format!("{GR}/review/list/{user}.xml"),
            Response::ok(format!(
                "<?xml version=\"1.0\" encoding=\"UTF-8\"?><GoodreadsResponse>\
                 <reviews start=\"{}\" end=\"{count}\" total=\"{count}\">{}</reviews>\
                 </GoodreadsResponse>",
                count.min(1),
                reviews.concat()
            )),
        );
    }

    pub fn connect_goodreads(&self) {
        self.core.begin_connect("goodreads").unwrap();
        self.core.finish_connect("goodreads").unwrap();
    }

    pub fn sync_goodreads(&self, library: &LibraryId) -> ServiceSyncReport {
        let report = sync_all(&self.core, library).unwrap();
        assert!(report.errors.is_empty(), "{:?}", report.errors);
        report
    }
}

pub fn sync_all(core: &Core, library: &LibraryId) -> ApiResult<ServiceSyncReport> {
    let preview = core.preview_service_sync(library, "goodreads")?;
    core.sync_service(library, "goodreads", &preview.picked())
}
