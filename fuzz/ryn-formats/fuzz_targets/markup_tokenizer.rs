#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_formats::{Token, Tokenizer, local_name};

fuzz_target!(|data: &[u8]| {
    let src = String::from_utf8_lossy(data);
    let src: &str = &src;
    let mut tokenizer = Tokenizer::new(src);
    let mut count = 0usize;
    let mut last_start = 0usize;
    while let Some(token) = tokenizer.next() {
        count += 1;
        // Each token except an empty raw text after a start tag consumes at least one
        // byte, so the number of tokens is bounded by the source length.
        assert!(count <= 2 * src.len() + 2, "the tokenizer does not advance");
        let range = tokenizer.token_range();
        assert!(range.start >= last_start, "token ranges go backwards");
        last_start = range.start;
        // Callers slice the source with the range; it must lie on char boundaries.
        let _ = &src[range];
        match token {
            Token::Start { name, attrs, .. } => {
                let _ = local_name(name);
                for (attr, _) in attrs {
                    let _ = local_name(attr);
                }
            }
            Token::End { name } => {
                let _ = local_name(name);
            }
            Token::Text(_) | Token::Raw(_) => {}
        }
    }
});
