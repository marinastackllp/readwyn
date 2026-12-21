#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_formats::fuzz_api::pdf_object_lexer as Lexer;

fuzz_target!(|data: &[u8]| {
    let _ = Lexer::new(data, 0).parse_object();

    let mut lexer = Lexer::new(data, 0);
    loop {
        let before = lexer.pos;
        let Some(Ok(token)) = lexer.next_token() else {
            break;
        };
        let _ = lexer.object_from(token, 0);
        if lexer.pos <= before {
            break;
        }
    }
});
