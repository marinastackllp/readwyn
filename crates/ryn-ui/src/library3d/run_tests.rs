use std::ffi::OsString;

use super::*;

fn vars(set: &'static [(&'static str, &'static str)]) -> impl Fn(Knob) -> Option<OsString> {
    move |knob| {
        set.iter()
            .find(|(n, _)| *n == knob.name())
            .map(|(_, v)| OsString::from(v))
    }
}

#[core::prelude::v1::test]
fn the_run_mode_is_off_without_its_variable() {
    assert!(config_of(vars(&[])).is_none());
    let others = vars(&[
        ("READWYN_3D_LIBRARY", "Home"),
        ("READWYN_3D_RUN_OUT", "/tmp/out.txt"),
        ("READWYN_3D_RUN_MINUTES", "5"),
        ("READWYN_3D_RUN_STAY", "1"),
        ("READWYN_3D_RUN_LEAVE", "1"),
    ]);
    assert!(config_of(others).is_none());
}

#[core::prelude::v1::test]
fn the_run_mode_reads_its_variables() {
    let config = config_of(vars(&[
        ("READWYN_3D_RUN", "nook.run"),
        ("READWYN_3D_RUN_MINUTES", "2.5"),
        ("READWYN_3D_RUN_STAY", "1"),
    ]))
    .expect("READWYN_3D_RUN turns the run mode on");
    assert_eq!(config.file, PathBuf::from("nook.run"));
    assert_eq!(config.out, PathBuf::from("/tmp/readwyn-3d-run.txt"));
    assert_eq!(config.minutes, Some(2.5));
    assert!(config.stay && !config.leave && config.library.is_none());
}
