use super::*;
use crate::support::entry;

#[test]
fn each_text_of_an_entry_loses_its_hidden_characters() {
    let mut dirty = entry(1);
    dirty.title = " Sample\u{202e}\tBook\u{0} ".to_owned();
    dirty.subtitle = Some("\u{200b}".to_owned());
    dirty.authors = vec!["Ada\u{7}\nSample".to_owned()];
    dirty.translators = vec!["Tom\u{2066} Sample".to_owned()];
    dirty.description = "One.\r\n\r\n \u{202e}Two.\u{1b}[31m\u{2028}Three.\n".to_owned();
    dirty.genres = vec!["\u{feff}Adventure".to_owned()];
    let clean = check_entry(dirty).unwrap();
    assert_eq!(clean.title, "Sample Book");
    assert_eq!(clean.subtitle, None);
    assert_eq!(clean.authors, ["Ada Sample"]);
    assert_eq!(clean.translators, ["Tom Sample"]);
    assert_eq!(clean.description, "One.\nTwo.[31m\nThree.");
    assert_eq!(clean.genres, ["Adventure"]);
    assert_eq!(check_entry(clean.clone()), Ok(clean));
}
