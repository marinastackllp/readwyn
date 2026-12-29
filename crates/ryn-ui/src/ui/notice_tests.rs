use super::*;

#[test]
fn only_a_strong_notice_draws_its_first_line_semibold() {
    assert_eq!(title_weight(Title::Plain), FontWeight(400.));
    let board = include_str!("../../../../design/quire/LibraryOfflineList.dc.html");
    let strong = title_weight(Title::Strong).0;
    let title = format!("<b style=\"font-weight: {strong};\">Can’t reach");
    assert!(board.contains(&title), "{title}");
}
