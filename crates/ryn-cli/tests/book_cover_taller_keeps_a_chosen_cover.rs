//! `book cover ID --taller` and a cover that the user chose: the cover stays, as the help of the
//! option says, and the answer says that nothing was replaced.

mod common;

use std::sync::{Arc, Mutex};

use common::{Home, moby};
use ryn_api::calls::*;
use ryn_api::{BookEdit, BookId, CoverSource, LibraryId};
use ryn_core::Core;
use ryn_fixtures::books::cover_jpeg_sized;
use ryn_http::{FakeHttp, HttpClient, HttpError, Method, Request, Response};

const SEARCH: &str = "https://www.googleapis.com/books/v1/volumes?q=";
const COVER: &str = "https://books.google.com/books/content?id=g1";

type Step = Box<dyn FnOnce() + Send>;

/// Google Books with a cover of 800 x 1200 pixels for the book [`moby`]. Open Library knows no book.
struct Sources {
    answers: FakeHttp,
    /// Runs once, while the cover downloads.
    during_the_download: Mutex<Option<Step>>,
}

impl Sources {
    fn new() -> Arc<Sources> {
        let answers = FakeHttp::new();
        answers.on(
            Method::Get,
            SEARCH,
            Response::ok(format!(
                r#"{{"totalItems":1,"items":[{{"id":"g1","volumeInfo":{{"title":"Moby-Dick","imageLinks":{{"thumbnail":"{COVER}"}}}}}}]}}"#
            )),
        );
        answers.on(Method::Get, COVER, Response::ok(jpeg(800, 1200)));
        Arc::new(Sources {
            answers,
            during_the_download: Mutex::new(None),
        })
    }
}

impl HttpClient for Sources {
    fn send(&self, request: &Request) -> Result<Response, HttpError> {
        if request.url.starts_with(COVER)
            && let Some(step) = self.during_the_download.lock().unwrap().take()
        {
            step();
        }
        self.answers.send(request)
    }
}

fn jpeg(width: u16, height: u16) -> Vec<u8> {
    cover_jpeg_sized([200, 120, 40], [20, 20, 80], width, height)
}

fn library(core: &Core) -> LibraryId {
    core.libraries().unwrap()[0].id.clone()
}

/// Sets an image of the user, 400 x 600 pixels, as the cover, as Edit details does.
fn choose_cover(core: &Core, book: BookId) {
    let library = library(core);
    let image = core
        .cover_image(&library, book, &CoverSource::Pasted(jpeg(400, 600)))
        .unwrap();
    assert!(image.origin.is_chosen());
    let edit = BookEdit {
        cover: Some(Some(image)),
        ..BookEdit::default()
    };
    core.edit_details(&library, book, &edit).unwrap();
}

/// The bytes of the stored cover.
fn cover(core: &Core, book: BookId) -> Option<Vec<u8>> {
    let path = core.book(&library(core), book).unwrap().row.cover_path?;
    Some(std::fs::read(path).unwrap())
}

#[test]
fn a_chosen_cover_stays_and_the_sources_get_no_request() {
    let sources = Sources::new();
    let home = Home::with_metadata_sources(sources.clone());
    let id = home.add(&moby());
    choose_cover(&home.core, BookId(id));

    let answer = home
        .run(&["book", "cover", &id.to_string(), "--taller"])
        .json();

    assert_eq!(answer["replaced"], false, "{answer}");
    assert!(cover(&home.core, BookId(id)) == Some(jpeg(400, 600)));
    assert!(sources.answers.requests_to(Method::Get, SEARCH).is_empty());
}

#[test]
fn a_cover_that_the_user_chooses_during_the_fetch_stays() {
    let sources = Sources::new();
    let home = Home::with_metadata_sources(sources.clone());
    let id = home.add(&moby());
    let core = home.core.clone();
    *sources.during_the_download.lock().unwrap() =
        Some(Box::new(move || choose_cover(&core, BookId(id))));

    let answer = home
        .run(&["book", "cover", &id.to_string(), "--taller"])
        .json();

    assert!(sources.during_the_download.lock().unwrap().is_none());
    assert_eq!(answer["replaced"], false, "{answer}");
    assert!(cover(&home.core, BookId(id)) == Some(jpeg(400, 600)));
}

#[test]
fn a_smaller_cover_that_the_user_did_not_choose_is_replaced() {
    let home = Home::with_metadata_sources(Sources::new());
    let mut spec = moby();
    spec.cover = Some(jpeg(400, 600));
    let id = home.add(&spec);
    assert!(cover(&home.core, BookId(id)).is_some());

    let answer = home
        .run(&["book", "cover", &id.to_string(), "--taller"])
        .json();

    assert_eq!(answer["replaced"], true, "{answer}");
    assert!(cover(&home.core, BookId(id)) == Some(jpeg(800, 1200)));
}
