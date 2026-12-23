use super::*;

#[test]
fn the_holder_names_the_output_folder_and_a_strange_name_becomes_safe() {
    // SAFETY: no other test of this crate reads DC_LEASE_HOLDER.
    unsafe { std::env::remove_var("DC_LEASE_HOLDER") };
    assert_eq!(holder(), "local");
    unsafe { std::env::set_var("DC_LEASE_HOLDER", "build-pools") };
    assert_eq!(out_dir(), r"C:\work\out\build-pools");
    unsafe { std::env::set_var("DC_LEASE_HOLDER", r"..\a b") };
    assert_eq!(holder(), "-a-b");
    unsafe { std::env::remove_var("DC_LEASE_HOLDER") };
}

#[test]
fn the_preparation_stops_the_programs_of_the_tree_and_keeps_only_the_folder_of_the_holder() {
    let script = prepare_script("build-pools");
    assert!(script.contains("Stop-Process -Force"));
    assert!(script.contains(r#"StartsWith("C:\work\""#));
    assert!(script.contains(r#"StartsWith("C:\var\""#));
    assert!(script.contains("Stop-ScheduledTask"));
    assert!(script.contains("$_.Name -ne 'build-pools'"));
}

#[test]
fn only_a_new_lease_of_the_pool_of_the_vms_prepares_the_vm() {
    assert!(is_new(Some("readwyn-windows"), Some("1")));
    assert!(!is_new(Some("readwyn-windows"), Some("0")));
    assert!(!is_new(Some("readwyn-linux"), Some("1")));
    assert!(!is_new(None, None));
}
