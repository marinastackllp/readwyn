use std::process::Command;

const REPLACED: &str = "RYN_UI_REPLACED_APP";

#[test]
fn restart_in_a_child() {
    if std::env::var_os(REPLACED).is_none() {
        return;
    }
    let program = std::env::current_exe().unwrap();
    std::fs::remove_file(&program).unwrap();
    let mut cx = gpui::TestAppContext::single();
    cx.update(crate::restart);
    cx.run_until_parked();
    assert_eq!(cx.restarted_program(), Some(program));
}

#[test]
fn a_restart_starts_the_app_that_a_package_put_in_the_place_of_the_running_one() {
    let me = std::env::current_exe().unwrap();
    let program = me.with_file_name(format!("ryn-ui-replaced-{}", std::process::id()));
    std::fs::hard_link(&me, &program).unwrap();
    let status = Command::new(&program)
        .args([
            "--exact",
            "restart_of_a_replaced_app_tests::restart_in_a_child",
            "--nocapture",
        ])
        .env(REPLACED, "1")
        .status()
        .unwrap();
    let _ = std::fs::remove_file(&program);
    assert!(status.success(), "{status}");
}
