use std::time::Duration;

use ryn_kindle::krds;

const SIGNATURE: [u8; 8] = [0, 0, 0, 0, 0, 0x1A, 0xB1, 0x26];

fn nested_objects(depth: usize) -> Vec<u8> {
    let mut out = SIGNATURE.to_vec();
    out.push(0x02);
    out.extend(1i64.to_be_bytes());
    out.push(0x01);
    out.extend(1i32.to_be_bytes());
    for _ in 0..depth {
        out.extend([0xFE, 0x00, 0x00, 0x00]);
    }
    out.extend(std::iter::repeat_n(0xFF, depth));
    out
}

/// The parsed value is dropped on the thread with the large stack too, because its drop recurses as
/// deep as the parse.
#[test]
fn fuzz_deeply_nested_krds_objects_are_rejected() {
    let data = nested_objects(20_000);
    let rejected = ryn_test_rules::cpu::within_on_stack(
        512 << 20,
        Duration::from_secs(1),
        "a parse of 20,000 nested objects",
        move || krds::parse(&data).is_none(),
    );
    assert!(
        rejected,
        "a KRDS file with 20,000 nested objects must be rejected, not parsed by recursion"
    );
}
