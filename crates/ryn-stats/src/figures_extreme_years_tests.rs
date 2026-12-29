use super::super::zone::Fixed;
use super::tests::{book, session};
use super::*;

const TODAY: Day = Day::new(2026, 11, 3);

#[test]
fn sec_the_figures_of_the_year_i32_max_have_12_bars() {
    let far = Day::new(i32::MAX, 1, 1);
    let f = figures(&Fixed(0), &Facts::default(), StatsRange::Year, far, TODAY);
    assert_eq!(f.bars.len(), 12);
}

#[test]
fn sec_the_all_time_figures_of_a_session_before_year_1_start_in_year_1() {
    let mut session = session(0, "2026-01-01T00:00:00Z", 10);
    session.started = Timestamp(-9_000_000_000_000_000_000);
    let facts = Facts {
        books: vec![book("A", "B")],
        sessions: vec![session],
        reads: Vec::new(),
    };
    let f = figures(&Fixed(0), &facts, StatsRange::AllTime, TODAY, TODAY);
    assert_eq!((f.first, f.last), (Day::new(1, 1, 1), TODAY));
    assert_eq!(f.bars.len(), 2025 * 12 + 11, "from 0001-01 to 2026-11");
}
