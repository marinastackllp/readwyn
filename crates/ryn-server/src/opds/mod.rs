//! The OPDS catalogue of the server: reader apps on phones, tablets, and e-readers
//! browse the libraries and download books over the home network.
//!
//! The catalogue is OPDS 1.2 (Atom) over HTTP/1.1, on its own port (7314 by default). It
//! listens only while Readwyn server and "Share with reader apps" are on. Each request
//! needs the HTTP Basic authentication of one reader app ([`apps`]). The catalogue is
//! read only, and shows no reading data. `docs/information/server.md`,
//! "Reader apps (OPDS)", gives the reason for plain HTTP with Basic authentication.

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

/// A connection must send each whole request head within this time, counted from the
/// end of its last answer (or from its start). So a connection that idles between
/// requests, or sends a head one byte at a time, ends after it.
pub const HEAD_DEADLINE: Duration = Duration::from_secs(10);
/// The time that each write of an answer may take. The whole answer has no time limit.
const WRITE_TIMEOUT: Duration = Duration::from_secs(30);
/// The connections of the catalogue that signed in, at most. A connection that signs in
/// over the limit gets HTTP 503 and ends.
pub const MAX_CONNECTIONS: usize = 32;
/// The connections of the catalogue that signed in as one reader app, at most, so one
/// app cannot hold every place of [`MAX_CONNECTIONS`]. The same figure as
/// [`MAX_WAITING_PER_ADDRESS`]: a reader app that loads covers in parallel stays under it.
/// A connection over it gets HTTP 503 and ends.
pub const MAX_CONNECTIONS_PER_APP: usize = 16;
/// The connections that have not signed in yet, at most. A new connection to a full
/// gate closes the oldest waiting connection of the address with the most waiting
/// connections, so connections without the password cannot keep a reader app out.
pub const MAX_WAITING: usize = 64;
/// The connections of one address that have not signed in yet, at most. A new
/// connection of an address at the limit closes the oldest of that address, so one
/// device that opens connection after connection closes only its own. A reader app that
/// loads covers in parallel stays under it.
pub const MAX_WAITING_PER_ADDRESS: usize = 16;
/// The requests of one connection, at most.
const MAX_REQUESTS: u32 = 1000;

/// The realm of the Basic authentication: reader apps show it when they ask for the user
/// name and the password.
// Not UI text: the realm of the authentication of HTTP: a value of the protocol.
const REALM: &str = "Readwyn";

fn unauthorized() -> Response {
    Response::text(401, text!("server-catalogue-sign-in")).header(
        "WWW-Authenticate",
        // Not UI text: a header of HTTP.
        &format!("Basic realm=\"{REALM}\", charset=\"UTF-8\""),
    )
}

/// The place of a connection of the catalogue that signed in: one of all the places, and
/// one of the places of its reader app. Both are free again when the value drops.
pub struct OpdsPlace {
    pub(crate) _all: Place,
    pub(crate) of_app: KeyPlace,
}

/// The answer to a connection that signs in over [`MAX_CONNECTIONS`] or
/// [`MAX_CONNECTIONS_PER_APP`].
fn too_many() -> Response {
    Response::text(503, text!("server-catalogue-too-many")).header("Retry-After", "5")
}

/// Serves one connection of a reader app until it closes, idles, or the catalogue
/// stops or moves: `generation` is the generation of the listener that accepted it.
///
/// Until a request signs in, the connection holds `ticket` among the connections that
/// wait ([`MAX_WAITING`]), and an answer to a request that does not sign in (401, 405,
/// 503) ends it. The first request that signs in takes one of the [`MAX_CONNECTIONS`]
/// places and one of the [`MAX_CONNECTIONS_PER_APP`] places of its reader app; without a
/// free place, it gets HTTP 503 and the connection ends. A later request that signs in
/// as another reader app takes a place of that app.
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
            // "Network" or the port changed: the connection belongs to the old
            // listener.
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

/// True if a browser marks `request` as a request of a page of another site
/// (`Sec-Fetch-Site` `cross-site` or `same-site`): a web page that loads a URL of the
/// catalogue as an image, a script, or a frame. The browser sends the Basic credentials
/// that it keeps for the catalogue with it, so the time or the error of the load would
/// tell the page which books the library has. A web page can do this without DNS
/// rebinding (`names`). A user who types the address, and a page of the catalogue itself,
/// send `none` or `same-origin`. A reader app sends no `Sec-Fetch-Site`.
///
/// The catalogue answers such a request with HTTP 403 and `server-catalogue-other-site`,
/// before the authentication.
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
    // Before the password: a request that a browser makes for a page of another site (an
    // image or a script of that page) gets no answer, also with the password that the
    // browser keeps for the catalogue. A reader app sends no `Sec-Fetch-Site`.
    if is_from_another_site(request) {
        return Err(Response::text(403, text!("server-catalogue-other-site")));
    }
    // Before the password: a request under a name that is not this Mac gets no challenge,
    // so a browser that a web page sends here shows no password box (`names`).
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
