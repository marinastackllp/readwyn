use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use ryn_reader::css::Stylesheet;

#[test]
fn sec_style_rule_matching_is_bounded() {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        // A sheet of about 2 MB: one rule body with 1,000,000 selectors `a`.
        let mut css = "a,".repeat(999_999);
        css.push_str("a{font-style:italic}");
        let mut sheet = Stylesheet::default();
        sheet.add(&css);
        // A chapter of 10,000 `<b>` elements: each open asks the sheet once.
        let mut italic = 0usize;
        for _ in 0..10_000 {
            if sheet.declarations("b", &[]).italic == Some(true) {
                italic += 1;
            }
        }
        let _ = tx.send(italic);
    });
    match rx.recv_timeout(Duration::from_secs(10)) {
        Ok(italic) => assert_eq!(italic, 0, "a rule for `a` must not apply to `b`"),
        Err(_) => panic!(
            "matching 10,000 elements against a sheet of 1,000,000 rules took more than 10 s: \
             the rule count is not bounded and the rules are not indexed by tag"
        ),
    }
}
