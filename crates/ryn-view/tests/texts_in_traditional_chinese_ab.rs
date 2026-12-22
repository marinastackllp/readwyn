//! "This device" in Traditional Chinese, the fault AB2 of the second review of the other
//! languages (`docs/ui/text.md`, "The check of the screens in each language"): a Kobo
//! without a model name has no maker, and the texts that say "this { $maker }" wrote "這台
//! 裝置", with the word for "device" in the place of a name. Each such text has its own
//! message for "this device". The language of a process is set once, before its first text,
//! so this test has a binary of its own.

use ryn_api::{Day, DeviceFeature as F, DeviceInfo, DeviceKind};
use ryn_view::sync;

#[test]
fn a_device_without_a_model_name_is_this_device() {
    ryn_text::set_language(ryn_text::Decision {
        language: "zh-Hant".to_owned(),
        wanted: "zh-Hant".to_owned(),
    });
    assert_eq!(ryn_text::language(), "zh-Hant");
    let unknown = DeviceInfo {
        kind: DeviceKind::Kobo,
        model: None,
        ..Default::default()
    };
    assert_eq!(sync::named_maker(&unknown), None);
    assert_eq!(sync::unavailable_title(&unknown), "在這台裝置上無法使用");
    assert!(
        sync::pick_once_text(&unknown).contains("對於這台裝置，"),
        "{}",
        sync::pick_once_text(&unknown)
    );
    let facts = sync::CardFacts {
        maker: &sync::maker_of(&unknown),
        known_maker: false,
        kind: DeviceKind::Kobo,
        // A Kobo whose database Readwyn does not know: nothing goes to it.
        lacks: &[
            F::HighlightColors,
            F::MyWords,
            F::ProgressToDevice,
            F::ReadingToDevice,
            F::HighlightsToDevice,
            F::CollectionsToDevice,
        ],
        library: "Home library",
        adding: false,
        shares_no_book: false,
    };
    let [_, to] = sync::direction_cards(None, None, &facts, ryn_api::Timestamp(0));
    assert_eq!(
        to.text,
        "沒有任何內容會從書庫傳送到這台裝置。下方列表說明原因。"
    );

    // A Kobo with a model name keeps its maker.
    let clara = DeviceInfo {
        kind: DeviceKind::Kobo,
        model: Some("Kobo Clara 2E".into()),
        ..Default::default()
    };
    assert_eq!(sync::named_maker(&clara).as_deref(), Some("Kobo"));
    assert_eq!(sync::unavailable_title(&clara), "在這台 Kobo 上無法使用");
}

/// AB3: the streak date of the stats stays whole. "3–25 8月 2026" broke before the no-break
/// space after "月" (GPUI), then between "8" and "月": the month of a date is joined.
#[test]
fn the_month_of_a_date_stays_whole() {
    ryn_text::set_language(ryn_text::Decision {
        language: "zh-Hant".to_owned(),
        wanted: "zh-Hant".to_owned(),
    });
    let (a, b) = (Day::new(2026, 8, 3), Day::new(2026, 8, 25));
    let date = ryn_view::stats::span(a, b, true);
    assert_eq!(date, "3\u{2060}–25\u{a0}8\u{2060}月\u{a0}2026");
}
