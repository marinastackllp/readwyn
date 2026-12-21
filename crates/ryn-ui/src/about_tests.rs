use super::*;

#[test]
fn the_tagline_names_the_system() {
    assert_eq!(
        tagline("mac"),
        "Your ebook library, reader and Kobo companion for the Mac."
    );
    assert_eq!(
        tagline("linux"),
        "Your ebook library, reader and Kobo companion for Linux."
    );
    assert_eq!(
        tagline("windows"),
        "Your ebook library, reader and Kobo companion for Windows."
    );
}

#[test]
fn the_credit_is_the_text_of_the_boards() {
    let boards = [
        include_str!("../../../design/quire/About.dc.html"),
        include_str!("../../../design/quire/LinuxAbout.dc.html"),
    ];
    for board in boards {
        assert!(board.contains(text!("about-credit")));
    }
}
