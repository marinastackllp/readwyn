use super::*;

fn stream_of(doc: &Document, id: u32) -> &Stream {
    match doc.objects.get(&id) {
        Some(Object::Stream(stream)) => stream,
        _ => panic!("object {id} is not a stream"),
    }
}

#[test]
fn stream_lengths_that_end_in_a_long_blank_run_load_in_linear_time() {
    for blank in [&b"  "[..], b"%\n"] {
        ryn_test_rules::cpu::assert_linear(
            "the load of streams whose lengths end in blanks",
            25,
            |objects| {
                let mut pdf = b"%PDF-1.4\n".to_vec();
                for id in 1..=objects {
                    let length = 500 * objects;
                    pdf.extend_from_slice(
                        format!("{id} 0 obj<</Length {length}>>stream\nBT ET\nendstream\n")
                            .as_bytes(),
                    );
                }
                pdf.extend(blank.repeat(1_000 * objects / blank.len()));
                (objects as u32, pdf)
            },
            |(objects, pdf)| {
                let doc = Document::load(&pdf).unwrap();
                assert_eq!(stream_of(&doc, 1).data, b"BT ET");
                assert_eq!(stream_of(&doc, objects).data, b"BT ET");
            },
        );
    }
}
