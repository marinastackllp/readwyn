use super::*;

#[test]
fn a_linux_desktop_reduces_motion_when_it_turns_animations_off() {
    assert!(
        !linux_reduce(None, None),
        "without the portal, motion is on"
    );
    assert!(!linux_reduce(Some(true), None));
    assert!(
        linux_reduce(Some(false), None),
        "GNOME: enable-animations false"
    );
    assert!(
        linux_reduce(None, Some(0.0)),
        "KDE: AnimationDurationFactor 0"
    );
    assert!(!linux_reduce(None, Some(1.0)));
    assert!(
        !linux_reduce(None, Some(0.5)),
        "KDE: faster animations still move"
    );
    assert!(linux_reduce(Some(true), Some(0.0)));
}
