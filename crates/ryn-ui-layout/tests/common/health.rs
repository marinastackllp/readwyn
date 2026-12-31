use super::*;
use gpui::{Entity, VisualTestContext};
use ryn_api::health::*;
use ryn_ui::LibraryWindow;
use ryn_view::health::HealthTab;
use ryn_view::state::Screen;

pub fn panel() -> Fake {
    let mut fake = Fake::new(vec![
        detail(row(1, "Middlemarch", &["George Eliot"])),
        detail(row(2, "Middlemarch", &["Eliot, George"])),
        detail(row(3, "MIDDLEMARCH", &["George Eliot"])),
    ]);
    let book = |id: u64, author: &str| DuplicateBook {
        row: row(id, "Middlemarch", &[author]),
        size: 1_800_000,
    };
    let counts = Check::ALL
        .iter()
        .map(|check| CheckCount {
            check: *check,
            count: u32::from(*check == Check::Case),
            ignored: 0,
        })
        .collect();
    fake.health = Some(LibraryHealth {
        duplicates: vec![DuplicateGroup {
            strength: MatchStrength::SameEdition,
            reason: "ISBN 9780141439549".into(),
            books: vec![book(1, "George Eliot"), book(2, "Eliot, George")],
        }],
        duplicate_count: 1,
        checks: counts,
        fields: DetailField::DEFAULT.to_vec(),
        unchecked: 0,
    });
    fake.findings = vec![Findings {
        check: Check::Case,
        findings: vec![Finding {
            row: row(3, "MIDDLEMARCH", &["George Eliot"]),
            detail: "Title in capitals".into(),
        }],
        total: 1,
        ignored: 0,
        settled: 0,
        ignored_findings: Vec::new(),
    }];
    fake
}

pub fn small_cover() -> Fake {
    let mut fake = panel();
    fake.findings = vec![Findings {
        check: Check::SmallCover,
        findings: vec![Finding {
            row: row(1, "Middlemarch", &["George Eliot"]),
            detail: "The cover is 500 pixels high".into(),
        }],
        total: 1,
        ignored: 0,
        settled: 2,
        ignored_findings: Vec::new(),
    }];
    fake
}

pub fn checks_of(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, check: Check) {
    update(view, vcx, |v, _, cx| {
        v.go(Screen::Health, cx);
        v.set_health_tab(HealthTab::Checks, cx);
        v.select_check(check, cx);
    });
}

pub fn found_details() -> ryn_view::health::fetch::FetchDetails {
    ryn_view::health::fetch::FetchDetails {
        job: Some(JobId(7)),
        library: Some(LibraryId("home".into())),
        found: Some(FoundDetails {
            job: Some(JobId(7)),
            books: 2,
            changes: vec![DetailsChange {
                book: BookId(1),
                title: "Middlemarch".into(),
                authors: vec!["George Eliot".into()],
                thumb: None,
                fields: vec![
                    FoundField {
                        field: DetailField::Description,
                        value: FoundValue::Text("A study of provincial life.".into()),
                        source: "openlibrary".into(),
                        source_name: "Open Library".into(),
                    },
                    FoundField {
                        field: DetailField::Isbn,
                        value: FoundValue::Text("9780141439549".into()),
                        source: "openlibrary".into(),
                        source_name: "Open Library".into(),
                    },
                ],
            }],
            kept: vec![KeptDetails {
                book: BookId(2),
                title: "Middlemarch".into(),
                reason: DetailsKept::NotFound,
            }],
        }),
        reviewing: false,
        saving: false,
        unticked: Default::default(),
    }
}
