use super::*;

fn when(busiest_month: u8, month_seconds: Vec<u64>) -> ReviewCard {
    ReviewCard::When {
        busiest_month,
        month_seconds,
        favourite_hour: 22,
        by_hour: vec![0; 24],
    }
}

#[test]
fn the_longest_time_read_rounds_to_hours() {
    assert_eq!(hours_minutes(u64::MAX), "5,124,095,576,030,431 h");
}

#[test]
fn the_most_words_round_to_tenths_of_a_million() {
    assert_eq!(words(u64::MAX), "18446744073709.5 million");
}

#[test]
fn the_when_card_names_the_busiest_month_and_its_time() {
    let mut seconds = vec![0; 12];
    seconds[2] = 7200;
    let text = card_text(2026, &when(3, seconds));
    assert_eq!(text.headline, "March was your busiest month");
    assert_eq!(
        text.line.as_deref(),
        Some("2 hours in the Readwyn reader. And you read most at 10 pm.")
    );
}

#[test]
fn a_when_card_without_a_month_of_1_to_12_shows_no_month() {
    for month in [0, 13, u8::MAX] {
        let text = card_text(2026, &when(month, vec![3600; 12]));
        assert_eq!(text.kicker, "When you read");
        assert_eq!(text.headline, "You read most at 10 pm");
        assert_eq!(text.line, None);
    }
}

#[test]
fn a_when_card_without_the_time_of_its_month_shows_no_month() {
    let text = card_text(2026, &when(12, vec![3600; 11]));
    assert_eq!(text.headline, "You read most at 10 pm");
    assert_eq!(text.line, None);
}
