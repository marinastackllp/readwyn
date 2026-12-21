//! The names of the arrows of Stats for a screen reader: each says the period that it goes
//! to, not only "Previous" and "Next".

use super::*;

#[test]
fn each_arrow_names_the_period_that_it_goes_to() {
    assert_eq!(step_spoken(StatsRange::Week, false), "Previous week");
    assert_eq!(step_spoken(StatsRange::Month, false), "Previous month");
    assert_eq!(step_spoken(StatsRange::Year, false), "Previous year");
    assert_eq!(step_spoken(StatsRange::Week, true), "Next week");
    assert_eq!(step_spoken(StatsRange::Month, true), "Next month");
    assert_eq!(step_spoken(StatsRange::Year, true), "Next year");
}
