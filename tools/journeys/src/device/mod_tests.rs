use super::*;

#[test]
fn a_journey_names_an_image_of_a_real_e_reader() {
    let kobo = Section {
        image: "kobo-libra-colour".into(),
    };
    assert_eq!(validate(&kobo), Ok(()));
    assert_eq!(image("kindle-classic").unwrap().kind, Kind::Kindle);
    assert_eq!(image("kobo-libra-colour").unwrap().volume, "readwyn-kobo");
    let unknown = Section {
        image: "kobo-libra-2".into(),
    };
    assert_eq!(
        validate(&unknown),
        Err("no e-reader image \"kobo-libra-2\": kobo-libra-colour, kindle-classic".into())
    );
    assert_eq!(sql_check_built(), Ok(()));
}

#[test]
fn each_image_has_its_own_name_and_volume() {
    for (i, a) in IMAGES.iter().enumerate() {
        for b in &IMAGES[i + 1..] {
            assert_ne!(a.name, b.name);
            assert_ne!(a.volume, b.volume);
        }
    }
}

#[test]
fn an_eject_that_the_app_holds_busy_for_a_moment_holds_at_the_next_try() {
    use std::time::Duration;
    let mut tries = 0;
    let held = eject_again(Duration::from_secs(5), Duration::ZERO, || {
        tries += 1;
        if tries < 3 {
            Err(Wrong::App("dissented by readwyn".into()))
        } else {
            Ok(())
        }
    });
    assert_eq!(held, Ok(Some("dissented by readwyn".into())));
    assert_eq!(
        held_again("ejected /Volumes/K".into(), Some("busy".into())),
        "ejected /Volumes/K (ejected again: busy)"
    );
    assert_eq!(
        eject_again(Duration::from_secs(5), Duration::ZERO, || Ok(())),
        Ok(None)
    );
}

#[test]
fn an_app_that_keeps_the_volume_fails_and_a_machine_error_ends_at_once() {
    use std::time::Duration;
    let kept = eject_again(Duration::ZERO, Duration::ZERO, || {
        Err(Wrong::App("busy".into()))
    });
    assert!(matches!(kept, Err(Wrong::App(e)) if e.contains("still holds") && e.contains("busy")));
    let mut tries = 0;
    let machine = eject_again(Duration::from_secs(5), Duration::ZERO, || {
        tries += 1;
        Err(Wrong::Machine("no udisks".into()))
    });
    assert_eq!(machine, Err(Wrong::Machine("no udisks".into())));
    assert_eq!(tries, 1);
}
