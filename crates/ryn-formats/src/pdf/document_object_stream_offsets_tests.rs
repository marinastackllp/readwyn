use super::*;

fn string_bytes(objects: &[(u32, Object)]) -> usize {
    objects
        .iter()
        .map(|(_, object)| match object {
            Object::String(s) => s.len(),
            _ => 0,
        })
        .sum()
}

#[test]
fn sec_object_stream_entries_at_one_offset_do_not_multiply_the_object() {
    // An object stream of 10,000 entries, all "1 0": object 1 at offset 0. At First
    // stands one literal string of 10 KB. The decoded data is about 50 KB. (A hostile
    // file uses /N 1000000 and a string of 1 MB: about 1 TB of copies.)
    let entries = 10_000usize;
    let string_len = 10 * 1024;
    let mut data = Vec::new();
    for _ in 0..entries {
        data.extend_from_slice(b"1 0 ");
    }
    let first = data.len();
    data.push(b'(');
    data.extend(std::iter::repeat_n(b'A', string_len));
    data.push(b')');
    let decoded_len = data.len();

    let stream = Stream {
        dict: Dict(vec![
            (b"Type".to_vec(), Object::Name(b"ObjStm".to_vec())),
            (b"N".to_vec(), Object::Int(entries as i64)),
            (b"First".to_vec(), Object::Int(first as i64)),
        ]),
        data,
    };
    let document = Document::new(HashMap::new(), Dict::default());

    let mut read = HashMap::new();
    let mut left = usize::MAX;
    let mut decode_left = u64::MAX;
    document.read_object_stream(&stream, &mut read, &mut left, &mut decode_left);
    let out: Vec<(u32, Object)> = read.into_iter().collect();

    assert!(
        out.iter()
            .any(|(id, object)| *id == 1
                && matches!(object, Object::String(s) if s.len() == string_len)),
        "object 1 of the object stream must load as a string of {string_len} bytes"
    );
    let held = string_bytes(&out);
    assert!(
        held <= decoded_len,
        "an object stream of {decoded_len} decoded bytes gave {} objects that hold {held} \
         bytes of strings: entries that point at one offset each parse and keep a new copy \
         of the object",
        out.len()
    );
}
