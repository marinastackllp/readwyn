use super::*;

#[test]
fn the_log_is_on_only_with_the_variable() {
    assert_eq!(level_of(None), None);
    assert_eq!(level_of(Some("1")), Some(log::LevelFilter::Info));
    assert_eq!(level_of(Some("debug")), Some(log::LevelFilter::Debug));
    assert_eq!(level_of(Some("warn")), Some(log::LevelFilter::Warn));
    assert_eq!(level_of(Some("0")), None);
    assert_eq!(level_of(Some("")), None);
}

#[test]
fn a_line_names_its_level_and_its_source() {
    assert_eq!(
        line(log::Level::Error, "gpui::window", "the frame failed"),
        "ERROR gpui::window: the frame failed"
    );
}
