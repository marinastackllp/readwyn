use ryn_api::reading_place::share_at;
use ryn_view::reader::footer::footer_percent;

#[test]
fn the_footer_gives_the_whole_percent_of_the_text_before_the_place() {
    let lengths = [60_000, 40_000];
    let shown = |place: u32| {
        let (chapter, offset) = if place < 60_000 {
            (0, place)
        } else {
            (1, place - 60_000)
        };
        footer_percent(share_at(&lengths, chapter, offset))
    };
    for percent in 0..100u32 {
        let place = percent * 1_000;
        assert_eq!(shown(place), u64::from(percent), "character {place}");
        let last = place + 999;
        assert_eq!(shown(last), u64::from(percent), "character {last}");
    }
    assert_eq!(shown(100_000), 100);
}
