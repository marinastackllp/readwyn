use crate::support::Env;
use ryn_api::Format;
use ryn_api::calls::*;
use ryn_fixtures::books;

const PAGES: usize = 6;
/// Page 3 is at 33 %, and 33 % of 6 pages is page 2.
const INDEX: usize = 2;

#[test]
fn the_kept_comic_opens_at_the_page_of_the_other_with_each_of_the_two_files() {
    for (file_of_the_other, looked_at) in
        [(false, false), (true, false), (false, true), (true, true)]
    {
        let env = Env::new();
        let lib = env.home_library();
        let added = |title: &str| {
            let comic = books::cbz(title, "Ines Okafor", PAGES);
            env.add_new_file(&lib, &format!("{title}.cbz"), &comic)
        };
        let kept = added("Night Tram");
        let other = added("Night Tram (digital)");
        let comic = env.core.open_comic(&lib, other).unwrap();
        env.core
            .set_reading_position(&lib, other, &comic.position_of(INDEX))
            .unwrap();
        env.core.close_reader(&lib, other).unwrap();

        if looked_at {
            let comic = env.core.open_comic(&lib, kept).unwrap();
            let first = comic.position_of(0);
            env.core.set_reading_position(&lib, kept, &first).unwrap();
            env.core.close_reader(&lib, kept).unwrap();
        }

        let file = file_of_the_other.then_some((Format::Cbz, other));
        env.merge(&lib, kept, other, file);

        let comic = env.core.open_comic(&lib, kept).unwrap();
        env.core.close_reader(&lib, kept).unwrap();
        let facts = env.core.book(&lib, kept).unwrap().comic.unwrap();
        assert_eq!(
            (comic.page_of(comic.position.as_ref()), facts.page),
            (INDEX, INDEX as u32 + 1),
            "the file of the other book: {file_of_the_other}, a look at the first page of the \
             kept book: {looked_at}"
        );
    }
}
