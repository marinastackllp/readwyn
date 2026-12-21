use super::*;

/// The work area of the screen of the captures, 1920 × 1200, over a taskbar of 48 px.
const AREA: (i32, i32) = (0, 1152);

#[test]
fn a_window_under_the_taskbar_moves_up_into_the_work_area() {
    // settings-libraries-command-line of the Tamil captures: the Settings window opened
    // 500 px high in the middle of the screen (top 350), then grew to 953 px. Its bottom
    // went past the taskbar and the bottom of the screen.
    let (top, bottom) = (350, 350 + 953);
    let up = lift(top, bottom, AREA.0, AREA.1);
    assert_eq!(up, 151);
    assert_eq!(
        bottom - up,
        AREA.1,
        "the bottom of the window is on the taskbar"
    );
    assert_eq!(lifted((520, 350, 880, 953), up), (520, 199, 880, 953));
}

#[test]
fn a_window_on_the_work_area_stays() {
    assert_eq!(lift(100, 1100, AREA.0, AREA.1), 0);
    assert_eq!(lift(100, AREA.1, AREA.0, AREA.1), 0);
}

#[test]
fn a_window_taller_than_the_work_area_keeps_its_top_on_the_screen() {
    assert_eq!(lift(40, 1240, AREA.0, AREA.1), 40);
    assert_eq!(lift(0, 1240, AREA.0, AREA.1), 0);
}

#[test]
fn the_client_area_of_the_window_holds_the_content() {
    // GPUI draws the title bar in the client area: the content starts under it.
    let content = (520, 382, 880, 960);
    assert!(holds_content((520, 350, 880, 992), content));
    assert!(
        holds_content((521, 351, 879, 993), content),
        "a scale rounds by a pixel"
    );
    assert!(
        !holds_content((0, 0, 1920, 1100), content),
        "the library window under it"
    );
    assert!(
        !holds_content((520, 350, 880, 900), content),
        "another bottom edge"
    );
}
