use std::time::Duration;

use super::*;

fn stream_of(doc: &Document, id: u32) -> &Stream {
    match doc.objects.get(&id) {
        Some(Object::Stream(stream)) => stream,
        _ => panic!("object {id} is not a stream"),
    }
}

#[test]
fn stream_lengths_that_end_in_a_long_blank_run_load_in_linear_time() {
    const OBJECTS: u32 = 1_000;
    const BLANKS: usize = 1_000_000;
    for blank in [&b"  "[..], b"%\n"] {
        let mut pdf = b"%PDF-1.4\n".to_vec();
        for id in 1..=OBJECTS {
            pdf.extend_from_slice(
                format!("{id} 0 obj<</Length 100000>>stream\nBT ET\nendstream\n").as_bytes(),
            );
        }
        pdf.extend(blank.repeat(BLANKS / blank.len()));
        let doc = ryn_test_rules::cpu::within(
            Duration::from_secs(2),
            "the load of streams whose lengths end in blanks",
            move || Document::load(&pdf).unwrap(),
        );
        assert_eq!(stream_of(&doc, 1).data, b"BT ET");
        assert_eq!(stream_of(&doc, OBJECTS).data, b"BT ET");
    }
}
