use super::*;

#[test]
fn the_probe_of_a_fault_of_the_e_reader_tries_the_database() {
    assert!(ryn_device::files::SYNCED_FILES.contains(&DATABASE));
}
