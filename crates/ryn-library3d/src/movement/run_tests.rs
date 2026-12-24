use super::*;

const TEXT: &str = "# A run.\nstart view upper\n0 down W Shift\n0.5 sweep 100 -10 0.25\n1 glide 0.9 # far\n1 back\n1.5 take\n1.6 place 0.5\n2 up W Shift\n3 end\n";

#[test]
fn a_run_reads_the_search_the_aim_and_the_click() {
    let run = Run::parse(
        "start entrance\n0 search Le  Guin\n1 aim sign 0.5\n1 click\n2 aim line 1\n2.5 snapshot top\n2.6 read\n3 end",
    )
    .unwrap();
    assert_eq!(
        run.actions,
        [
            (0.0, Action::Search("Le Guin".into())),
            (1.0, Action::Aim(Aim::Sign(0.5))),
            (1.0, Action::Click),
            (2.0, Action::Aim(Aim::Line(1.0))),
            (2.5, Action::Snapshot("top".into())),
            (2.6, Action::Read),
        ]
    );
    assert!(Run::parse("start entrance\n0 aim door 1\n1 end").is_err());
}

#[test]
fn a_run_reads_its_actions() {
    let run = Run::parse(TEXT).unwrap();
    assert_eq!(run.start, Start::View("upper".into()));
    assert_eq!(run.end, 3.0);
    assert_eq!(
        run.actions,
        [
            (0.0, Action::Down(vec![Key::W, Key::Shift])),
            (
                0.5,
                Action::Sweep {
                    dx: 100.0,
                    dy: -10.0,
                    seconds: 0.25
                }
            ),
            (1.0, Action::Glide(0.9)),
            (1.0, Action::Back),
            (1.5, Action::Take),
            (1.6, Action::Place(0.5)),
            (2.0, Action::Up(vec![Key::W, Key::Shift])),
        ]
    );
    assert!(
        Run::parse("0 down W\n1 end")
            .unwrap_err()
            .contains("no start")
    );
    let err = Run::parse("start entrance\n1 jump\n2 end").unwrap_err();
    assert!(err.starts_with("line 2: unknown entry"), "{err}");
}

#[test]
fn the_clock_gives_the_actions_in_order_and_stops_while_held() {
    let run = Run::parse(TEXT).unwrap();
    let mut clock = Clock::default();
    let t = clock.tick(&run, 1.0 / 60.0, false);
    assert_eq!(t.actions, [Action::Down(vec![Key::W, Key::Shift])]);
    let before = clock.time();
    let t = clock.tick(&run, 5.0, true);
    assert!(t.actions.is_empty() && !t.done);
    assert_eq!(clock.time(), before);
    let mut all = Vec::new();
    let mut look = (0.0, 0.0);
    let mut done = false;
    while !done {
        let t = clock.tick(&run, 1.0 / 60.0, false);
        all.extend(t.actions);
        look.0 += t.look.0;
        look.1 += t.look.1;
        done = t.done;
    }
    assert_eq!(all.len(), 5, "{all:?}");
    assert_eq!(all[0], Action::Glide(0.9));
    assert!(
        (look.0 - 100.0).abs() < 1e-6 && (look.1 + 10.0).abs() < 1e-6,
        "{look:?}"
    );
    assert!((clock.time() - 3.0).abs() < 1.0 / 60.0);
}

#[test]
fn a_sweep_spreads_over_its_frames() {
    let run = Run::parse("start entrance\n0 sweep 60 0 1\n2 end").unwrap();
    let mut clock = Clock::default();
    let first = clock.tick(&run, 0.25, false).look.0;
    let second = clock.tick(&run, 0.25, false).look.0;
    assert!((first - 15.0).abs() < 1e-9 && (second - 15.0).abs() < 1e-9);
}

#[test]
fn a_frame_misses_the_refresh_after_one_and_a_half_periods_or_a_long_gpu_time() {
    let hz = 60.0;
    let even = vec![1000.0 / 60.0; 120];
    let s = summary(&even, &[5.0; 120], hz);
    assert!(s.passes());
    assert_eq!(s.frames, 120);
    assert!((s.fps - 60.0).abs() < 1e-6);
    let mut one_late = even.clone();
    one_late[40] = 33.4;
    let s = summary(&one_late, &[5.0; 120], hz);
    assert_eq!(s.missed, 1);
    assert!(!s.passes());
    assert_eq!(s.interval[3], 33.4);
    let mut gpu = vec![5.0; 120];
    gpu[3] = 17.0;
    assert_eq!(summary(&even, &gpu, hz).gpu_over, 1);
    assert_eq!(index_at(0.5, 11), 5);
    assert_eq!(index_at(1.0, 11), 10);
}

#[test]
fn an_entry_waits_for_the_movement_that_an_entry_of_the_same_time_starts() {
    for (entry, action) in [
        ("glide 0.9", Action::Glide(0.9)),
        ("place 0.5", Action::Place(0.5)),
        ("take", Action::Take),
        ("click", Action::Click),
        ("search Dune", Action::Search("Dune".into())),
        ("down W", Action::Down(vec![Key::W])),
    ] {
        let run = Run::parse(&format!("start entrance\n0 {entry}\n0 back\n0 read\n0 end")).unwrap();
        let mut clock = Clock::default();
        let mut tick = |held| clock.tick(&run, 1.0 / 60.0, held);
        let first = tick(false);
        assert_eq!(first.actions, [action], "{entry}");
        assert!(!first.done, "{entry}");
        assert_eq!(tick(true).actions, [], "{entry}");
        assert_eq!(tick(false).actions, [Action::Back], "{entry}");
        assert_eq!(tick(true).actions, [], "{entry}");
        let last = tick(false);
        assert_eq!(last.actions, [Action::Read], "{entry}");
        assert!(last.done, "{entry}");
    }
}
