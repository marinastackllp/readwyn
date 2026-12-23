use std::sync::mpsc;
use std::thread;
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
    let (send, receive) = mpsc::channel();
    let worker = thread::Builder::new()
        .stack_size(512 << 20)
        .spawn(move || {
            let parsed = krds::parse(&data);
            let rejected = parsed.is_none();
            drop(parsed);
            let _ = send.send(rejected);
        })
        .expect("a thread");
    let rejected = receive
        .recv_timeout(Duration::from_secs(10))
        .expect("the parse ends within 10 s");
    let _ = worker.join();
    assert!(
        rejected,
        "a KRDS file with 20,000 nested objects must be rejected, not parsed by recursion"
    );
}
