//! The colours of the preview are the colours of Quire (`design/quire/tokens.json`).

use std::path::Path;

use ryn_quicklook::{Colours, colours};

fn rgb(tokens: &serde_json::Value, scheme: &str, name: &str) -> u32 {
    let value = tokens["appearance"][scheme][name].as_str().unwrap();
    u32::from_str_radix(value.trim_start_matches('#'), 16).unwrap()
}

fn check(tokens: &serde_json::Value, scheme: &str, colours: Colours) {
    assert_eq!(colours.win, rgb(tokens, scheme, "win"), "{scheme} win");
    assert_eq!(colours.ink, rgb(tokens, scheme, "ink"), "{scheme} ink");
    assert_eq!(
        colours.ink_2,
        rgb(tokens, scheme, "ink-2"),
        "{scheme} ink-2"
    );
    assert_eq!(colours.line, rgb(tokens, scheme, "line"), "{scheme} line");
    assert_eq!(
        colours.cover_blank,
        rgb(tokens, scheme, "cover-blank"),
        "{scheme} cover-blank"
    );
}

#[test]
fn sec_the_colours_are_the_tokens_of_quire() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../design/quire/tokens.json");
    let tokens: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    check(&tokens, "light", colours(false));
    check(&tokens, "dark", colours(true));
}
