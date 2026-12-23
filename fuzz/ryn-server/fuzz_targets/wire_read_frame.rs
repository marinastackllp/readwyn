#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_protocol::wire::{
    Admission, Call, Greeting, Hello, Opening, Reply, Standing, read_frame, write_frame,
};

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
