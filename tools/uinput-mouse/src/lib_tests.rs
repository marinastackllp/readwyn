use super::*;

fn args(list: &[&str]) -> Result<Args, String> {
    parse_args(&list.iter().map(|s| s.to_string()).collect::<Vec<_>>())
}

#[test]
fn the_arguments_are_delay_steps_dx_dy_and_an_interval() {
    let a = args(&["3", "40", "10", "-2", "0.02"]).unwrap();
    assert_eq!(
        (a.delay, a.steps, a.dx, a.dy, a.interval),
        (3.0, 40, 10, -2, 0.02)
    );
}

#[test]
fn the_interval_defaults_to_a_hundredth_of_a_second() {
    let a = args(&["0.5", "1", "0", "0"]).unwrap();
    assert_eq!((a.delay, a.interval), (0.5, 0.01));
}

#[test]
fn wrong_arguments_are_an_error() {
    assert!(args(&["3", "40", "10"]).is_err());
    assert!(args(&["3", "4.5", "10", "0"]).is_err());
    assert!(args(&["x", "40", "10", "0"]).is_err());
    assert!(args(&["-1", "40", "10", "0"]).is_err());
    assert!(args(&["3", "40", "10", "0", "-0.1"]).is_err());
    assert!(args(&["3", "40", "3000000000", "0"]).is_err());
}

#[test]
fn the_ioctl_numbers_are_those_of_linux_input_uinput() {
    assert_eq!(UI_SET_EVBIT, 0x4004_5564);
    assert_eq!(UI_SET_KEYBIT, 0x4004_5565);
    assert_eq!(UI_SET_RELBIT, 0x4004_5566);
    assert_eq!(UI_DEV_CREATE, 0x5501);
    assert_eq!(UI_DEV_DESTROY, 0x5502);
}

#[test]
fn the_device_is_a_uinput_user_dev() {
    let dev = user_dev("readwyn test mouse");
    // The name (80 bytes), the input id (4 u16), ff_effects_max, and 4 arrays of 64 i32.
    assert_eq!(dev.len(), 80 + 8 + 4 + 4 * 64 * 4);
    assert_eq!(&dev[..18], b"readwyn test mouse");
    assert!(dev[18..80].iter().all(|b| *b == 0));
    // BUS_VIRTUAL, vendor 0x1234, product 0x5678, version 1.
    assert_eq!(&dev[80..88], &[3, 0, 0x34, 0x12, 0x78, 0x56, 1, 0]);
    assert!(dev[88..].iter().all(|b| *b == 0));
}

#[test]
fn an_event_is_a_time_of_zero_then_type_code_and_value() {
    let e = event(EV_REL, REL_Y, -5);
    assert!(e[..16].iter().all(|b| *b == 0));
    assert_eq!(&e[16..], &[2, 0, 1, 0, 0xfb, 0xff, 0xff, 0xff]);
}

#[test]
fn the_device_lines_print_as_a_python_list() {
    assert_eq!(py_list(&[]), "[]");
    assert_eq!(
        py_list(&[
            "N: Name=\"readwyn test mouse\"".into(),
            "it's".into(),
            "a\\b".into()
        ]),
        r#"['N: Name="readwyn test mouse"', "it's", 'a\\b']"#
    );
}
