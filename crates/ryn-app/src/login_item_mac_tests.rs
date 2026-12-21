use std::path::Path;

use super::*;

#[test]
fn the_agent_of_the_bundle_has_a_label_of_its_own() {
    assert_ne!(BUNDLE_LABEL, LABEL);
    let plist = include_str!("../../../macos/server-agent.plist");
    assert!(
        plist.contains(&format!("<string>{BUNDLE_LABEL}</string>")),
        "{plist}"
    );
    assert!(!plist.contains(LABEL), "{plist}");
    let make_app = include_str!("../../../tools/make-app");
    assert!(
        make_app.contains(&format!(
            "Contents/Library/LaunchAgents/{BUNDLE_LABEL}.plist"
        )),
        "tools/make-app copies the agent under another name"
    );
}

#[test]
fn the_bundle_is_the_app_folder_of_contents_macos() {
    let exe = Path::new("/Applications/Readwyn.app/Contents/MacOS/readwyn");
    assert_eq!(
        app_bundle(exe),
        Some(Path::new("/Applications/Readwyn.app"))
    );
    let spaced = Path::new("/Users/admin/My Apps/Readwyn Beta.app/Contents/MacOS/readwyn");
    assert_eq!(
        app_bundle(spaced),
        Some(Path::new("/Users/admin/My Apps/Readwyn Beta.app"))
    );
}

#[test]
fn a_binary_outside_contents_macos_of_an_app_has_no_bundle() {
    for exe in [
        "/tmp/app",
        "/Users/admin/readwyn/target/debug/readwyn",
        "/Users/admin/readwyn/target/debug/deps/readwyn-0123456789abcdef",
        "/Applications/Readwyn.app/Contents/Resources/readwyn",
        "/Applications/Readwyn.app/Contents/MacOS/helpers/readwyn",
        "/Applications/Readwyn/Contents/MacOS/readwyn",
        "/Applications/.app/Contents/MacOS/readwyn",
        "readwyn",
    ] {
        assert_eq!(app_bundle(Path::new(exe)), None, "{exe}");
    }
}

#[test]
fn a_bundle_registers_with_the_app_service_whatever_its_status() {
    // The status of `SMAppService` does not take part: NotFound after
    // `sfltool resetbtm` is no reason to leave the bundle.
    assert_eq!(registration(true, true, false), Registration::AppService);
    assert_eq!(registration(true, true, true), Registration::AppService);
}

#[test]
fn launchctl_loads_the_agent_only_outside_the_sandbox() {
    assert_eq!(registration(false, true, false), Registration::Launchctl);
    assert_eq!(registration(false, false, false), Registration::Launchctl);
    assert_eq!(registration(true, false, false), Registration::Launchctl);
    assert!(matches!(
        registration(true, false, true),
        Registration::Unavailable(_)
    ));
    assert!(matches!(
        registration(false, true, true),
        Registration::Unavailable(_)
    ));
}
