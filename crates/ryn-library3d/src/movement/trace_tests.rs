use super::*;

const TEXT: &str = "# A walk.\nworld room\nstart 1 0 2 90\n0 down W Shift\n0.5 look 10 -2 # a glance\n1.25 up W\n1.5 down C\n1.6 up C\n2 end\n";

#[test]
fn a_trace_reads_and_writes_its_text() {
    let trace = Trace::parse(TEXT).unwrap();
    assert_eq!(trace.world, "room");
    assert_eq!(trace.start, Vec3::new(1.0, 0.0, 2.0));
    assert_eq!(trace.yaw_deg, 90.0);
    assert_eq!(
        trace.events,
        [
            (0.0, Event::Down(vec![Key::W, Key::Shift])),
            (0.5, Event::Look(10.0, -2.0)),
            (1.25, Event::Up(vec![Key::W])),
            (1.5, Event::Down(vec![Key::C])),
            (1.6, Event::Up(vec![Key::C])),
        ]
    );
    let mut input = Input::default();
    Key::C.apply(&mut input, true);
    Key::V.apply(&mut input, true);
    assert!(input.crouch && input.tiptoe && !input.moves() && !input.walks());
    assert_eq!(trace.end, 2.0);
    assert_eq!(Trace::parse(&trace.to_string()).unwrap(), trace);
}

#[test]
fn a_wrong_line_names_its_number() {
    let err = Trace::parse("world a\nstart 0 0 0 0\n1 down Q\n2 end").unwrap_err();
    assert!(err.starts_with("line 3: unknown key"), "{err}");
    let err = Trace::parse("world a\nstart 0 0 0 0\n1 up W\n0.5 down W\n2 end").unwrap_err();
    assert!(err.contains("the time goes back"), "{err}");
    assert!(Trace::parse("world a\n1 end").is_err());
}
