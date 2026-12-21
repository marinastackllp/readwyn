//! [`write_frame_from`] writes the same bytes as [`write_frame`], from a stream.

use super::*;

#[test]
fn a_streamed_body_gives_the_same_bytes_as_a_body_in_memory() {
    let body: Vec<u8> = (0..200_000u32).map(|i| (i % 251) as u8).collect();
    let header = Reply::Ok(serde_json::json!({ "len": body.len() }));
    let mut in_memory = Vec::new();
    write_frame(&mut in_memory, &header, &body).unwrap();
    let mut streamed = Vec::new();
    write_frame_from(&mut streamed, &header, body.len() as u64, &mut &body[..]).unwrap();
    assert_eq!(streamed, in_memory);
    let (read, read_body): (Reply, Vec<u8>) = read_frame(&mut &streamed[..]).unwrap();
    assert_eq!(read, header);
    assert_eq!(read_body, body);
}

#[test]
fn a_streamed_body_stops_at_its_length() {
    let mut streamed = Vec::new();
    let mut source = &b"abcdef"[..];
    write_frame_from(&mut streamed, &Call::Ping, 4, &mut source).unwrap();
    let mut in_memory = Vec::new();
    write_frame(&mut in_memory, &Call::Ping, b"abcd").unwrap();
    assert_eq!(streamed, in_memory);
    assert_eq!(source, b"ef");
}

#[test]
fn a_streamed_body_that_ends_early_is_an_error() {
    let mut streamed = Vec::new();
    let error = write_frame_from(&mut streamed, &Call::Ping, 10, &mut &b"abc"[..]).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::UnexpectedEof);
}
