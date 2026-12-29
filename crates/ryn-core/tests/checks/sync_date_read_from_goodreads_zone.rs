use crate::support::Env;
use ryn_api::BookId;
use ryn_api::calls::*;

const PIRANESI: BookId = BookId(7);

#[test]
fn the_date_read_of_goodreads_keeps_its_day_west_of_goodreads() {
    ryn_test_rules::own_process!();
    // In Honolulu (UTC-10), midnight of Goodreads (UTC-8) is still the day before.
    // Nothing read the time zone of the process before.
    unsafe { std::env::set_var("TZ", "Pacific/Honolulu") };

    let env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);
    env.on_goodreads();
    env.goodreads_has(&["<review><id>507</id>\
         <book><id type=\"integer\">50202953</id><isbn13>9781635575637</isbn13><title>T</title>\
         <authors><author><id>1</id><name>A</name></author></authors></book><rating>0</rating>\
         <shelves><shelf name=\"read\" id=\"1\" exclusive=\"true\"></shelf>\
         <shelf name=\"favorites\" id=\"2\" exclusive=\"false\"></shelf></shelves>\
         <started_at></started_at><read_at>Wed Jan 03 00:00:00 -0800 2024</read_at>\
         <date_updated>Mon Jan 08 10:00:00 -0800 2024</date_updated><body></body></review>"
        .to_owned()]);
    env.connect_goodreads();

    env.core.set_status(&lib, PIRANESI, None).unwrap();
    let piranesi = |preview: ryn_api::ServiceSyncPreview| {
        preview.changes.into_iter().find(|c| c.book == PIRANESI)
    };
    env.sync_goodreads(&lib);
    let again = env.core.preview_service_sync(&lib, "goodreads").unwrap();
    let change = piranesi(again);
    assert!(
        change.is_none(),
        "nothing changed on either side: {change:?}"
    );
}
