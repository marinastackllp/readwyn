pub mod apps;
pub mod catalogue;
pub mod feed;
pub mod http;
pub mod names;

use ryn_text::text;
use std::io::{BufReader, BufWriter};
use std::net::TcpStream;
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::limits::{KeyPlace, Place, Ticket};
use crate::server::Server;
use catalogue::Catalogue;
use http::{Deadline, ReadError, Response, read_request};

pub const HEAD_DEADLINE: Duration = Duration::from_secs(10);
const WRITE_TIMEOUT: Duration = Duration::from_secs(30);
/// The connections that signed in. One over the limit gets HTTP 503.
pub const MAX_CONNECTIONS: usize = 32;
/// One reader app cannot hold every place of [`MAX_CONNECTIONS`]. An app that loads covers in
/// parallel stays under it.
pub const MAX_CONNECTIONS_PER_APP: usize = 16;
/// The connections that have not signed in. A full gate closes the oldest one of the address with
/// the most, so they cannot keep a reader app out.
pub const MAX_WAITING: usize = 64;
/// The connections of one address that have not signed in. A reader app that loads covers in
/// parallel stays under it.
pub const MAX_WAITING_PER_ADDRESS: usize = 16;
/// The requests of one connection.
const MAX_REQUESTS: u32 = 1000;

// Not UI text: the realm of the authentication of HTTP: a value of the protocol.
const REALM: &str = "Readwyn";

fn unauthorized() -> Response {
    Response::text(401, text!("server-catalogue-sign-in")).header(
        "WWW-Authenticate",
        // Not UI text: a header of HTTP.
        &format!("Basic realm=\"{REALM}\", charset=\"UTF-8\""),
    )
}

pub struct OpdsPlace {
    pub(crate) _all: Place,
    pub(crate) of_app: KeyPlace,
}

fn too_many() -> Response {
    Response::text(503, text!("server-catalogue-too-many")).header("Retry-After", "5")
}

pub fn serve(server: Arc<Server>, stream: TcpStream, generation: u64, ticket: Ticket) {
    let _ = stream.set_write_timeout(Some(WRITE_TIMEOUT));
    let _ = stream.set_nodelay(true);
    let Ok(read) = stream.try_clone() else {
        return;
    };
    let mut read = BufReader::new(Deadline::new(read));
    let mut write = BufWriter::new(stream);
    let mut ticket = Some(ticket);
    let mut place: Option<OpdsPlace> = None;
    for served in 1..=MAX_REQUESTS {
        read.get_ref().set(Instant::now() + HEAD_DEADLINE);
        let request = match read_request(&mut read) {
            Ok(request) => request,
            Err(ReadError::Closed | ReadError::Io(_)) => return,
            Err(ReadError::Bad) => {
                let _ = Response::text(400, text!("server-catalogue-bad-request"))
                    .write(&mut write, false, true);
                return;
            }
        };
        let close = request.close || served == MAX_REQUESTS;
        let head_only = request.method == "HEAD";
        let response = if server.opds_generation() != generation {
            Response::text(503, text!("server-catalogue-moved"))
        } else {
            match sign_in(&server, &request) {
                Err(response) => response,
                Ok(app) => {
                    if place.as_ref().is_some_and(|p| p.of_app.key() != app.id) {
                        place = None;
                    }
                    if place.is_none() {
                        place = server.opds_place(&app.id);
                        if place.is_some()
                            && let Some(ticket) = ticket.take()
                        {
                            ticket.pass();
                        }
                    }
                    match place {
                        Some(_) => Catalogue {
                            core: server.core(),
                            server_id: server.id(),
                            name: server.name(),
                            app: &app,
                            now: server.now(),
                        }
                        .answer(&request),
                        None => too_many(),
                    }
                }
            }
        };
        let ends = close || place.is_none() || matches!(response.status, 401 | 403 | 421 | 503);
        if response.write(&mut write, head_only, ends).is_err() || ends {
            return;
        }
    }
}

/// A page of another site can load a URL of the catalogue as an image, and the browser adds the
/// Basic credentials that it keeps: the time or the error of the load tells the page which books
/// the library has.
/// A typed address sends `none`, and a reader app sends no `Sec-Fetch-Site`.
pub fn is_from_another_site(request: &http::Request) -> bool {
    // Not UI text: a header of HTTP and its values.
    request.header("Sec-Fetch-Site").is_some_and(|site| {
        site.eq_ignore_ascii_case("cross-site") || site.eq_ignore_ascii_case("same-site")
    })
}

fn sign_in(server: &Arc<Server>, request: &http::Request) -> Result<ryn_api::ReaderApp, Response> {
    if !server.catalogue_open() {
        return Err(Response::text(503, text!("server-catalogue-off")));
    }
    if request.method != "GET" && request.method != "HEAD" {
        return Err(Response::text(405, text!("server-catalogue-read-only"))
            // Not UI text: a header of HTTP and its value.
            .header("Allow", "GET, HEAD"));
    }
    if is_from_another_site(request) {
        return Err(Response::text(403, text!("server-catalogue-other-site")));
    }
    // Before the password, so a browser that a web page sends here shows no password box.
    // Not UI text: a header of HTTP.
    let host = request.header("Host");
    if !server.opds_host_allowed(host) {
        return Err(Response::text(421, text!("server-catalogue-other-name")));
    }
    let Some((user, password)) = request.basic_auth() else {
        return Err(unauthorized());
    };
    server
        .sign_in_reader_app(&user, &password)
        .ok_or_else(unauthorized)
}

#[cfg(test)]
#[path = "mod_other_site_tests.rs"]
mod other_site_tests;
