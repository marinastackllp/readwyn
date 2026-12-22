//! The text that an input method of X11 sends to the app: COMPOUND_TEXT, which
//! `vendor/xim-ctext` decodes for GPUI. The bytes come from another process, so no bytes may
//! end the app.

use std::sync::Mutex;

/// The bytes that Xlib 1.8 makes of each text (`Xutf8TextListToTextProperty` with
/// `XCompoundTextStyle`, in a desktop with IBus).
const OF_XLIB: &[(&[u8], &str)] = &[
    (b"", ""),
    (b"\xdf", "ß"),
    (b"\xe4", "ä"),
    (b"\xe9", "é"),
    (b"\xb4", "´"),
    (b"\x1b-b\xa4", "€"),
    (b"Stra\xdfe", "Straße"),
    (b"a\x1b-b\xa4b", "a€b"),
    (
        b"na\xefve \x1b-Y\xb4caf\x1b-A\xe9\x1b-Y\xa1 \x1b%G\xe2\x80\x93\x1b%@ 10 \x1b-b\xa4",
        "naïve “café” – 10 €",
    ),
    (
        b"P\x1b-B\xf8\x1b-A\xedli\x1b-B\xb9 \xbelu\xbbou\xe8k\x1b-A\xfd k\x1b-B\xf9\xf2",
        "Příliš žluťoučký kůň",
    ),
    (
        b"\x1b-L\xbf\xe0\xd8\xd2\xd5\xe2, \xdc\xd8\xe0",
        "Привет, мир",
    ),
    (b"\x1b-F\xc3\xe5\xe9\xdc \xf3\xef\xf5", "Γειά σου"),
    (b"\x1b-C\xc6", "Ĉ"),
    (b"\x1b-D\xc0", "Ā"),
    (b"\x1b-_\xd0", "Ŵ"),
    (b"\x1b%G\xd7\x90\xd7\x91\xd7\x92\x1b%@", "אבג"),
    (b"\x1b$(BF|K\\8l%F%9%H", "日本語テスト"),
    // The three characters that the tables of Microsoft give in another form.
    (b"\x1b$(B%i!A%a%s", "ラ〜メン"),
    (b"\x1b$(B!B!]", "‖−"),
    (b"\x1b)I\xb1", "ｱ"),
    (b"\x1b(J~", "‾"),
    (b"\x1b$(BCfJ8;zId!$\x1b$(A2bJT\x1b$(B!#", "中文字符，测试。"),
    (b"\x1b$(CGQ19>n\x1b(B \x1b$(C=CGh", "한국어 시험"),
    // GL and GR change apart: the "é" stays Latin-1 beside a set of two bytes.
    (b"a\x1b$(BF|\xe9\x1b$(CGQ\x1b(Bb\x1b$(BCf\xdf", "a日é한b中ß"),
    (b"\x1b%G\xf0\x9f\x91\x8d\xf0\x9f\x8f\xbd\x1b%@ ok", "👍🏽 ok"),
];

/// Forms of the specification that are not in the texts above.
const OF_THE_SPECIFICATION: &[(&[u8], &str)] = &[
    (b"\x1b$)C\xc7\xd1\x1b$)A\xce\xc4", "한文"),
    (b"\x1b$(D0!", "丂"),
    (b"\x1b-M\xfd\xfe", "ış"),
    (b"\x1b-T\xa1", "ก"),
    (b"\x1b(J\\", "¥"),
    // The marks of the direction of a text.
    (b"\x9b2]\x1b-H\xe0\x9b]a", "אa"),
    (b"a\tb\nc", "a\tb\nc"),
    // The set from before the UTF-8 comes back after it.
    (b"\x1b$(BF|\x1b%G\xc3\xa9\x1b%@F|", "日é日"),
];

fn decode(bytes: &[u8]) -> String {
    match xim_ctext::compound_text_to_utf8(bytes) {
        Ok(text) => text,
        Err(e) => panic!("an error ends the app (zed-xim): {bytes:02X?}: {e}"),
    }
}

#[test]
fn the_text_of_an_input_method_arrives_as_it_was_typed() {
    for (bytes, text) in OF_XLIB.iter().chain(OF_THE_SPECIFICATION) {
        assert_eq!(decode(bytes), *text, "{bytes:02X?}");
    }
}

#[test]
fn a_set_that_the_app_does_not_know_loses_only_its_own_text() {
    let cases: &[(&[u8], &str)] = &[
        // CNS 11643 in GL, and a set without a name in GR.
        (b"a\x1b$(G!!\x1b(Bb\xe9", "abé"),
        (b"a\x1b-z\xe9b\x1b-A\xe9", "abé"),
        // An extended segment: the length, the name of the encoding, and the text.
        (b"a\x1b%/2\x80\x89big5-0\x02\xa4\xa4b", "ab"),
    ];
    for (bytes, text) in cases {
        assert_eq!(decode(bytes), *text, "{bytes:02X?}");
    }
}

#[test]
fn broken_and_short_bytes_lose_only_themselves() {
    let cases: &[(&[u8], &str)] = &[
        (b"\x1b", ""),
        (b"a\x1b", "a"),
        (b"a\x1b%", "a"),
        (b"a\x1b$(", "a"),
        (b"a\x1b\xe9", "aé"),
        // UTF-8 without its end, with one byte, and with a broken character.
        (b"\x1b%G", ""),
        (b"\x1b%Ga", "a"),
        (b"\x1b%G\xc3\xa9", "é"),
        (b"\x1b%Ga\xffb\xc3\x1b%@c", "abc"),
        // Half a character of a set of two bytes.
        (b"\x1b$(BF|F", "日"),
        (b"\x1b$(BF|F\x1b(Ba", "日a"),
        // An extended segment that is longer than the text, and one without a length.
        (b"a\x1b%/1\xff\xffb", "a"),
        (b"a\x1b%/1", "a"),
        (b"a\x9b", "a"),
        (b"a\x85b", "ab"),
    ];
    for (bytes, text) in cases {
        assert_eq!(decode(bytes), *text, "{bytes:02X?}");
    }
}

#[test]
fn no_bytes_give_an_error() {
    for (bytes, _) in OF_XLIB.iter().chain(OF_THE_SPECIFICATION) {
        for end in 0..bytes.len() {
            decode(&bytes[..end]);
            decode(&bytes[end..]);
        }
    }
    for a in 0..=u8::MAX {
        decode(&[a]);
        for b in 0..=u8::MAX {
            decode(&[a, b]);
            decode(&[0x1b, a, b, 0xe9, 0x41]);
            decode(&[0x1b, b'$', b'(', a, b, 0x41]);
            decode(&[0x1b, b'%', b'/', b'1', a, b, 0x41]);
        }
    }
    // A deterministic xorshift generator, so that a failure repeats. Half of the bytes are
    // those of the escape sequences.
    let mut state = 0x9E37_79B9_7F4A_7C15_u64;
    let mut random = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let of_escapes = b"\x1b\x1b\x1b$()-%/ABCDGIJ@\x9b1]\x80\x02";
    for _ in 0..100_000 {
        let length = random() % 24;
        let bytes: Vec<u8> = (0..length)
            .map(|_| match random() {
                n if n % 2 == 0 => of_escapes[(n >> 8) as usize % of_escapes.len()],
                n => (n >> 8) as u8,
            })
            .collect();
        decode(&bytes);
    }
}

/// What a person types is private: the log names the kind of the loss only.
#[test]
fn a_loss_goes_to_the_log_without_the_text() {
    struct Lines(Mutex<Vec<String>>);
    impl log::Log for Lines {
        fn enabled(&self, _: &log::Metadata) -> bool {
            true
        }
        fn log(&self, record: &log::Record) {
            let line = record.args().to_string();
            self.0.lock().expect("no panic in the log").push(line);
        }
        fn flush(&self) {}
    }
    static LINES: Lines = Lines(Mutex::new(Vec::new()));
    log::set_logger(&LINES).expect("the only logger of this test program");
    log::set_max_level(log::LevelFilter::Trace);

    assert_eq!(decode(b"secret\x1b$(G!!\x1b(B word"), "secret word");
    let lines = LINES.0.lock().expect("no panic in the log");
    let line = "a part of a text from the input method is lost: UnknownSet";
    assert!(lines.iter().any(|l| l == line), "{lines:?}");
    assert!(!lines.iter().any(|l| l.contains("secret")), "{lines:?}");
}
