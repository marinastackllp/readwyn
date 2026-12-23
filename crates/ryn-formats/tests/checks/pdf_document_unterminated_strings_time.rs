use std::time::Duration;

use ryn_formats::pdf::read_metadata_bytes;

const UNITS: usize = 300_000;

#[test]
fn sec_unterminated_strings_after_obj_do_not_make_the_load_quadratic() {
    let mut data = b"%PDF-1.4\n".to_vec();
    for _ in 0..UNITS {
        data.extend_from_slice(b"1 0 obj (");
    }
    let _ = ryn_test_rules::cpu::within(
        Duration::from_secs(25),
        "read_metadata_bytes of many unterminated strings after `obj`",
        move || read_metadata_bytes(&data).is_ok(),
    );
}
