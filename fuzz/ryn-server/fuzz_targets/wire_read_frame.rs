#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_protocol::wire::{
    Admission, Call, Greeting, Hello, Opening, Reply, Standing, read_frame, write_frame,
};

// Input: 1 selector byte, then the stream.
// - Bits 0 to 2 of the selector choose the type of the header: a call (what the server
//   reads from a signed-in Mac), a reply, a greeting, an admission (what the app reads
//   from a server), a hello, an opening, or a standing.
// - If bit 3 is set, the rest is one JSON header: the target puts it in a frame with the
//   right length and an empty body, so the fuzzer reaches the JSON without seeds.
//   Otherwise the rest is the raw stream of frames.
// The target reads frames until the first error, as the loop of a connection does, and
// writes each frame that it read again.

macro_rules! drain {
    ($ty:ty, $stream:expr) => {{
        let mut reader: &[u8] = $stream;
        for _ in 0..64 {
            match read_frame::<$ty>(&mut reader) {
                Ok((value, body)) => {
                    let mut out = Vec::new();
                    let _ = write_frame(&mut out, &value, &body);
                }
                Err(_) => break,
            }
        }
    }};
}

fn framed(json: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(json.len() + 12);
    out.extend_from_slice(&(json.len() as u32).to_be_bytes());
    out.extend_from_slice(json);
    out.extend_from_slice(&0u64.to_be_bytes());
    out
}

fuzz_target!(|data: &[u8]| {
    let Some((&selector, rest)) = data.split_first() else {
        return;
    };
    let stream = if selector & 0x08 != 0 {
        framed(rest)
    } else {
        rest.to_vec()
    };
    match selector & 0x07 {
        0 | 7 => {
            let mut reader: &[u8] = &stream;
            for _ in 0..64 {
                match read_frame::<Call>(&mut reader) {
                    Ok((call, body)) => {
                        let _ = call.level();
                        let _ = call.local_only();
                        let mut out = Vec::new();
                        let _ = write_frame(&mut out, &call, &body);
                    }
                    Err(_) => break,
                }
            }
        }
        1 => drain!(Reply, &stream),
        2 => drain!(Greeting, &stream),
        3 => drain!(Admission, &stream),
        4 => drain!(Hello, &stream),
        5 => drain!(Opening, &stream),
        _ => drain!(Standing, &stream),
    }
});
