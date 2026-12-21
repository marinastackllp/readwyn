use super::*;

#[test]
fn a_when_card_without_a_month_of_1_to_12_marks_no_month_bar() {
    for month in [0, 13, u8::MAX] {
        let card = ReviewCard::When {
            busiest_month: month,
            month_seconds: vec![0; 12],
            favourite_hour: 22,
            by_hour: vec![0; 24],
        };
        let Some(CardVisual::When {
            busiest_month,
            month_seconds,
            ..
        }) = card_visual(&card)
        else {
            panic!("the card shows bars");
        };
        assert!(month_seconds.get(busiest_month).is_none());
    }
}
