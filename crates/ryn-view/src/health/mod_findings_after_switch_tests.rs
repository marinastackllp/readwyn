use super::tests::row;
use super::*;
use ryn_api::health::{CheckCount, Finding};

fn health_with_small_covers() -> LibraryHealth {
    LibraryHealth {
        checks: vec![CheckCount {
            check: Check::SmallCover,
            count: 1,
            ignored: 0,
        }],
        ..LibraryHealth::default()
    }
}

fn small_cover(book: u64, title: &str) -> Findings {
    Findings {
        check: Check::SmallCover,
        findings: vec![Finding {
            row: row(book, title),
            detail: "320 × 480".into(),
        }],
        total: 1,
        ignored: 0,
        settled: 0,
        ignored_findings: Vec::new(),
    }
}

#[test]
fn findings_of_the_library_before_do_not_show_after_a_switch() {
    let fiction = LibraryId("fiction".into());
    let classics = LibraryId("classics".into());
    let mut state = ViewState::default();
    state.select_library(fiction.clone());
    state.go(Screen::Health);

    let fiction_load = state
        .health_load_request()
        .expect("the panel of Fiction loads");
    state.apply_health(&fiction_load, health_with_small_covers());
    let fiction_findings = state
        .findings_request()
        .expect("the findings of Fiction load");
    assert_eq!(fiction_findings.library, fiction);
    assert_eq!(fiction_findings.check, Check::SmallCover);

    state.select_library(classics.clone());
    let classics_load = state
        .health_load_request()
        .expect("the panel of Classics loads");
    state.apply_health(&classics_load, health_with_small_covers());
    let classics_findings = state
        .findings_request()
        .expect("the findings of Classics load");
    assert_eq!(classics_findings.library, classics);
    state.apply_findings(&classics_findings, small_cover(3, "The Warden"));

    state.apply_findings(&fiction_findings, small_cover(5, "Piranesi"));

    assert_eq!(
        state.health.findings_of(Check::SmallCover),
        Some(&small_cover(3, "The Warden")),
        "a finding of Fiction in the panel of Classics acts on another book: \"Ignore\" and \
         \"Fetch a cover\" send only the number of the book"
    );
}
