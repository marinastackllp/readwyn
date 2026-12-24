use super::*;

const AREA: (i32, i32) = (0, 1152);

#[test]
fn a_window_under_the_taskbar_moves_up_into_the_work_area() {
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

const CONTENT: Bounds = (0, 0, 800, 600);
const PANIC: i32 = 101;

#[test]
fn a_capture_shoots_the_place_of_its_window() {
    let moved = (0, 20, 800, 600);
    assert_eq!(to_shoot(Some(CONTENT), |_| Ok(moved), || None), Ok(moved));
}

#[test]
fn a_capture_without_its_window_gives_no_place_to_shoot() {
    let gone = |_| Err("no window of the capture shows".to_owned());
    assert_eq!(
        to_shoot(Some(CONTENT), gone, || None),
        Err("no window of the capture shows".to_owned())
    );
    assert_eq!(
        to_shoot(Some(CONTENT), gone, || Some(PANIC)),
        Err("no window of the capture shows, ended with 0x65".to_owned())
    );
}

#[test]
fn a_capture_that_ended_gives_no_place_to_shoot() {
    assert_eq!(
        to_shoot(Some(CONTENT), Ok, || Some(PANIC)),
        Err("no window to shoot, ended with 0x65".to_owned())
    );
    assert_eq!(
        to_shoot(None, Ok, || Some(PANIC)),
        Err("no CONTENT line in 90 s, ended with 0x65".to_owned())
    );
}
