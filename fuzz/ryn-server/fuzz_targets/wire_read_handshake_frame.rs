#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_protocol::wire::{
    Admission, Hello, Opening, PairStep, ServerProof, read_handshake_frame, write_frame,
};

// Input: 1 selector byte, then the stream. This is what a peer that has not signed in
// sends to the server (inside TLS, protocol version 3), and what a server sends to a Mac
// before the Mac signs in.
// - Bit 0 of the selector chooses the type of the header: a hello or an opening.
// - Bit 1 reads a hello and then an opening from the same stream, as the handshake does.
// - Bit 2 reads the frames of a pairing instead: with bit 0, the frames of the server
//   (`ServerProof`, then `Admission`); without it, the frames of the Mac (`PairStep`).
// - If bit 3 is set, the rest is one JSON header: the target puts it in a frame with the
//   right length and an empty body, so the fuzzer reaches the JSON without seeds.
//   Otherwise the rest is the raw stream.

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
    let mut reader: &[u8] = &stream;
    if selector & 0x04 != 0 {
        let mut out = Vec::new();
        if selector & 0x01 != 0 {
            if let Ok((proof, _)) = read_handshake_frame::<ServerProof>(&mut reader) {
                let _ = write_frame(&mut out, &proof, &[]);
                let _ = proof.proves(&[0; 32], &[0; 32]);
            }
            while let Ok((admission, _)) = read_handshake_frame::<Admission>(&mut reader) {
                let _ = write_frame(&mut out, &admission, &[]);
            }
        } else {
            while let Ok((step, _)) = read_handshake_frame::<PairStep>(&mut reader) {
                let _ = write_frame(&mut out, &step, &[]);
            }
        }
    } else if selector & 0x02 != 0 {
        let Ok((hello, _)) = read_handshake_frame::<Hello>(&mut reader) else {
            return;
        };
        let mut out = Vec::new();
        let _ = write_frame(&mut out, &hello, &[]);
        if let Ok((opening, _)) = read_handshake_frame::<Opening>(&mut reader) {
            let _ = write_frame(&mut out, &opening, &[]);
        }
    } else if selector & 0x01 == 0 {
        if let Ok((hello, body)) = read_handshake_frame::<Hello>(&mut reader) {
            let mut out = Vec::new();
            let _ = write_frame(&mut out, &hello, &body);
        }
    } else if let Ok((opening, body)) = read_handshake_frame::<Opening>(&mut reader) {
        let mut out = Vec::new();
        let _ = write_frame(&mut out, &opening, &body);
    }
});
