use super::*;

#[test]
fn sec_object_stream_entries_at_one_offset_do_not_multiply_the_object() {
    const ENTRIES: u32 = 500;
    let string = vec![b'A'; 10 * 1024];
    let mut data: Vec<u8> = (1..=ENTRIES)
        .flat_map(|id| format!("{id} 0 ").into_bytes())
        .collect();
    let first = data.len();
    data.push(b'(');
    data.extend_from_slice(&string);
    data.push(b')');
    let decoded_len = data.len();

    let stream = Stream {
        dict: Dict(vec![
            (b"Type".to_vec(), Object::Name(b"ObjStm".to_vec())),
            (b"N".to_vec(), Object::Int(i64::from(ENTRIES))),
            (b"First".to_vec(), Object::Int(first as i64)),
        ]),
        data,
    };
    let document = Document::new(HashMap::new(), Dict::default());

    let mut read = HashMap::new();
    let mut left = usize::MAX;
    let mut decode_left = u64::MAX;
    document.read_object_stream(
        &stream,
        &mut read,
        &mut left,
        &mut decode_left,
        &Cell::new(MIN_OBJECT_MEMORY),
    );

    assert_eq!(read.get(&1), Some(&Object::String(string)));
    let held: usize = read
        .values()
        .map(|object| object.as_bytes().unwrap_or_default().len())
        .sum();
    assert!(
        held <= decoded_len,
        "an object stream of {decoded_len} decoded bytes gave {} objects that hold {held} bytes",
        read.len()
    );
}
