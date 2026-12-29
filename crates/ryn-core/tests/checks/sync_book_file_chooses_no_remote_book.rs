use crate::support::Env;
use ryn_api::calls::*;
use ryn_api::{BookEdit, ReadingStatus};
use ryn_fixtures::books::{self, BookSpec};
use ryn_http::Method;

const FORGED_ID: &str = "12345";

#[test]
fn sec_an_identifier_from_a_book_file_does_not_choose_the_goodreads_book() {
    let env = Env::new();
    let lib = env.core.create_library("Home").unwrap().id;

    // The fixture writes the ISBN into the OPF without escaping, so this adds a second identifier.
    let mut spec = BookSpec::new("Book A", "Some Author");
    spec.chapters = vec![books::paragraphs(3, 10, "word")];
    spec.isbn = Some(format!(
        "</dc:identifier>\n    <dc:identifier opf:scheme=\"goodreads\">{FORGED_ID}"
    ));
    let file = env.file("Book A.epub", &books::epub(&spec));
    let book = env.core.add_books(&lib, &[file]).unwrap().added[0];

    env.core
        .set_status(&lib, book, Some(ReadingStatus::Read))
        .unwrap();
    env.core.set_rating(&lib, book, Some(10)).unwrap();
    env.core
        .set_review(&lib, book, Some("Private thoughts on Book A.".to_owned()))
        .unwrap();

    let sent = env.add_new_book(&lib, "b.epub", &BookSpec::new("Book B", "Other Author"));
    let edit = BookEdit {
        identifiers: [("goodreads".to_owned(), Some("678".to_owned()))].into(),
        ..BookEdit::default()
    };
    env.core.edit_details(&lib, sent, &edit).unwrap();
    env.core.set_rating(&lib, sent, Some(6)).unwrap();

    env.on_goodreads();
    env.connect_goodreads();
    env.sync_goodreads(&lib);

    let writes = |id: &str| -> Vec<String> {
        let requests = env.http.requests();
        let written = requests
            .iter()
            .filter(|r| matches!(r.method, Method::Post | Method::Put));
        let of_the_book = written.filter(|r| {
            r.url.contains(&format!("/{id}"))
                || r.form_fields()
                    .iter()
                    .any(|(k, v)| (k == "book_id" || k == "user_status[book_id]") && v == id)
        });
        of_the_book
            .map(|r| format!("{:?} {} {:?}", r.method, r.url, r.form_fields()))
            .collect()
    };
    assert!(!writes("678").is_empty(), "the sync sends Book B");
    let forged = writes(FORGED_ID);
    assert!(
        forged.is_empty(),
        "only the file named Goodreads book {FORGED_ID}: {forged:#?}"
    );
}
