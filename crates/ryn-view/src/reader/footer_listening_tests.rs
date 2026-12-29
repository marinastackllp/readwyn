use super::tests::counted;
use crate::listen::reader::ListenOffer;

#[test]
fn the_footer_has_no_pages_left_while_the_player_bar_shows() {
    let mut model = counted(vec![]);
    model.place.spread.page = 1;
    assert_eq!(
        model.footer_end_text(false).as_deref(),
        Some("2 pages left in chapter"),
        "the pages left of the reading before listening"
    );
    model.listen.open = true;
    assert!(model.listen.bar_shows());
    assert_eq!(
        model.footer_end_text(false),
        None,
        "the player bar gives the only time left"
    );
    model.place.link_address = Some("https://example.com/tides".to_owned());
    assert_eq!(
        model.footer_end_text(false).as_deref(),
        Some("https://example.com/tides")
    );
    model.place.link_address = None;
    model.listen.offer = Some(ListenOffer::NoVoices);
    assert_eq!(
        model.footer_end_text(false).as_deref(),
        Some("2 pages left in chapter"),
        "the offer of a voice is no player bar"
    );
    model.listen.offer = None;
    assert_eq!(model.footer_end_text(false), None);
    model.listen.close();
    assert_eq!(
        model.footer_end_text(false).as_deref(),
        Some("2 pages left in chapter")
    );
}
