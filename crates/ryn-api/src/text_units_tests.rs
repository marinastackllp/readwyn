use super::*;

/// A path in a sentence is one unit: GPUI breaks a line at a space and beside "/", and
/// the joined path breaks at neither (`import-sandbox-note`).
#[test]
fn a_path_is_joined_into_one_unit() {
    assert_eq!(
        unbroken("~/Calibre Library"),
        "~\u{2060}/\u{2060}Calibre\u{00A0}Library"
    );
    assert_eq!(unbroken("Books"), "Books");
    assert_eq!(unbroken("C:\\Users"), "C\u{2060}:\u{2060}\\\u{2060}Users");
}

/// A separator dot stays on the line of the word before it: the notice of a run in Tamil
/// started its second line with "· தற்போது: Piranesi".
#[test]
fn a_separator_dot_stays_after_its_word() {
    assert_eq!(
        dots_after_words("2 books · now: Piranesi"),
        "2 books\u{00A0}\u{2060}· now: Piranesi"
    );
    assert_eq!(dots_after_words("Books"), "Books");
}

/// A step mark of a path of the settings stays on the line of the step before it: a line
/// that starts with "›" reads as a fault. A line may break after the mark.
#[test]
fn a_step_mark_stays_with_the_step_before_it() {
    assert_eq!(
        steps_after_words("Settings › Reading › Look Up"),
        "Settings\u{00A0}\u{2060}› Reading\u{00A0}\u{2060}› Look Up"
    );
    assert_eq!(steps_after_words("Settings"), "Settings");
}

/// The month of a date in Chinese and Japanese stays whole: "8月" could break between the
/// digit and "月". A text without a place of a break comes back as it is.
#[test]
fn a_month_is_joined_into_one_unit() {
    assert_eq!(joined("8月"), "8\u{2060}月");
    assert_eq!(joined("Aug"), "Aug");
    assert_eq!(joined("8월"), "8월");
    assert!(std::ptr::eq(joined("8月"), joined("8月")));
}

/// A date that a message makes of its parts stays whole in Japanese and Chinese, and breaks
/// at its spaces in the other languages.
#[test]
fn a_date_of_a_message_is_joined_but_for_its_spaces() {
    assert_eq!(
        joined_text("2026年12月から"),
        "2026\u{2060}年\u{2060}12\u{2060}月\u{2060}か\u{2060}ら"
    );
    assert_eq!(joined_text("自 2026年起"), "自 2026\u{2060}年\u{2060}起");
    assert_eq!(joined_text("Since May 2026"), "Since May 2026");
    assert_eq!(
        joined_text("2026年12\u{2060}月"),
        "2026\u{2060}年\u{2060}12\u{2060}月"
    );
}

/// A name in a sentence stays whole: the direction "デバイス\u{a0}→\u{a0}Readwyn" of
/// `sync-moves-back` broke inside "デバイス" on Windows. The rest of the sentence keeps its
/// places of a break, and a text without the name comes back as it is.
#[test]
fn a_name_in_a_sentence_is_joined() {
    assert_eq!(
        joined_in(
            "先にデバイス\u{a0}→\u{a0}Readwynを実行",
            "デバイス\u{a0}→\u{a0}Readwyn"
        ),
        "先にデ\u{2060}バ\u{2060}イ\u{2060}ス\u{a0}→\u{a0}Readwynを実行"
    );
    assert_eq!(
        joined_in("Run Device → Readwyn first", "Device → Readwyn"),
        "Run Device → Readwyn first"
    );
    assert_eq!(joined_in("先に実行", "デバイス"), "先に実行");
    assert_eq!(joined_in("先に実行", ""), "先に実行");
}

/// A message that the UI keeps as `&'static str` joins each name in it, and is made once: a
/// second call gives the same text. A message without a name comes back as it is.
#[test]
fn a_kept_message_joins_each_name_once() {
    let names = [
        "デバイス\u{a0}→\u{a0}Readwyn",
        "Readwyn\u{a0}→\u{a0}デバイス",
    ];
    let text = "先にデバイス\u{a0}→\u{a0}Readwynを、次にReadwyn\u{a0}→\u{a0}デバイスを実行";
    let joined = joined_in_message(text, &names);
    assert_eq!(
        joined,
        "先にデ\u{2060}バ\u{2060}イ\u{2060}ス\u{a0}→\u{a0}Readwynを、次にReadwyn\u{a0}→\u{a0}デ\u{2060}バ\u{2060}イ\u{2060}スを実行"
    );
    assert!(std::ptr::eq(joined, joined_in_message(text, &names)));
    let plain = "Run Device → Readwyn first";
    assert!(std::ptr::eq(
        joined_in_message(plain, &["Device → Readwyn"]),
        plain
    ));
}
