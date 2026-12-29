use ryn_client::files;
use ryn_protocol::wire::Call;

use crate::fake::{Answer, Fake, greeting};

#[test]
fn an_answer_that_does_not_read_names_the_other_device() {
    let odd = Fake::serve(greeting("odd", "Odd Mac"), |_| {
        Answer::Value(serde_json::json!({ "url": 7 }))
    });
    let pool = odd.pool();
    let of_a_call = pool.call::<Vec<String>>(Call::Ping).unwrap_err();
    let of_an_upload = files::upload_bytes(&pool, "x", None, b"some bytes").unwrap_err();
    for message in [of_a_call.message, of_an_upload.message] {
        assert!(message.contains("Odd Mac"), "{message}");
        for words_of_a_program in ["bad answer", "invalid type", "expected"] {
            assert!(!message.contains(words_of_a_program), "{message}");
        }
    }
}
