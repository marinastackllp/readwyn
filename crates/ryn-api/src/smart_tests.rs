use super::*;

fn rule(field: SmartField, condition: SmartCondition, value: &str) -> SmartRule {
    SmartRule {
        field,
        condition,
        value: value.into(),
    }
}

#[test]
fn a_name_of_a_newer_app_survives_a_round_trip_and_makes_an_unknown_rule() {
    let text =
        r#"{"matching":"most","rules":[{"field":"mood","condition":"feels_like","value":"calm"}]}"#;
    let rules: SmartRules = serde_json::from_str(text).unwrap();
    assert_eq!(rules.matching, SmartMatch::Other("most".into()));
    assert_eq!(rules.rules[0].state(), RuleState::Unknown);
    assert_eq!(serde_json::to_string(&rules).unwrap(), text);
}

#[test]
fn a_value_in_another_form_does_not_break_the_record() {
    let text = r#"{"rules":[{"field":"pages","condition":"is-under","value":300},
            {"field":"tag","condition":"is","value":{"any":["a"]}},
            {"field":["x"],"condition":7},{"value":null}]}"#;
    let rules: SmartRules = serde_json::from_str(text).unwrap();
    assert_eq!(rules.matching, SmartMatch::All);
    assert_eq!(rules.rules[0].value, "300");
    assert_eq!(rules.rules[0].state(), RuleState::Complete);
    assert_eq!(rules.rules[1].value, "");
    assert_eq!(rules.rules[1].state(), RuleState::NotComplete);
    assert_eq!(rules.rules[2].state(), RuleState::Unknown);
    assert_eq!(rules.rules[3].state(), RuleState::Unknown);
}

#[test]
fn a_condition_that_does_not_belong_to_its_field_is_unknown() {
    let wrong = rule(SmartField::Pages, SmartCondition::Contains, "1");
    assert_eq!(wrong.state(), RuleState::Unknown);
    let wrong = rule(SmartField::DateAdded, SmartCondition::Never, "");
    assert_eq!(wrong.state(), RuleState::Unknown);
}

#[test]
fn a_value_out_of_range_or_of_a_newer_app_does_not_count_as_complete() {
    let pages = |v| rule(SmartField::Pages, SmartCondition::IsUnder, v);
    assert_eq!(pages("0").state(), RuleState::Complete);
    assert_eq!(pages("-1").state(), RuleState::NotComplete);
    assert_eq!(pages("").state(), RuleState::NotComplete);
    assert_eq!(pages("many").state(), RuleState::NotComplete);
    assert_eq!(pages("1000001").state(), RuleState::NotComplete);
    let days = |v| rule(SmartField::LastRead, SmartCondition::InLastDays, v);
    assert_eq!(days("0").state(), RuleState::NotComplete);
    assert_eq!(days("36500").state(), RuleState::Complete);
    assert_eq!(days("36501").state(), RuleState::NotComplete);
    let rating = |v| rule(SmartField::Rating, SmartCondition::Is, v);
    // Quarter stars, 1 to 20, as every rating of the library (`ryn_api::rating`).
    assert_eq!(rating("20").state(), RuleState::Complete);
    assert_eq!(rating("2").state(), RuleState::Complete);
    assert_eq!(rating("15").state(), RuleState::Complete);
    assert_eq!(rating("1").state(), RuleState::Complete);
    assert_eq!(rating("0").state(), RuleState::Unknown);
    assert_eq!(rating("21").state(), RuleState::Unknown);
    let status = |v| rule(SmartField::Status, SmartCondition::Is, v);
    assert_eq!(status("to-read").state(), RuleState::Complete);
    assert_eq!(status(NO_STATUS).state(), RuleState::Complete);
    assert_eq!(status("paused").state(), RuleState::Unknown);
    assert_eq!(status("").state(), RuleState::NotComplete);
    let words = "x".repeat(MAX_SMART_VALUE + 1);
    assert_eq!(
        rule(SmartField::Author, SmartCondition::Is, &words).state(),
        RuleState::NotComplete
    );
}

#[test]
fn a_rule_without_a_value_is_complete_by_its_condition() {
    let never = rule(SmartField::LastRead, SmartCondition::Never, "");
    assert_eq!(never.state(), RuleState::Complete);
    assert_eq!(never.value_kind(), Some(SmartValue::Nothing));
}

#[test]
fn only_rules_that_a_finished_book_fails_make_it_leave() {
    let to_read = rule(SmartField::Status, SmartCondition::Is, "to-read");
    let read = rule(SmartField::Status, SmartCondition::Is, "read");
    let not_read = rule(SmartField::Status, SmartCondition::IsNot, "read");
    let pages = rule(SmartField::Pages, SmartCondition::IsUnder, "300");
    let of = |matching, rules: &[&SmartRule]| SmartRules {
        matching,
        rules: rules.iter().map(|&r| r.clone()).collect(),
    };
    assert!(of(SmartMatch::All, &[&to_read, &pages]).finishing_leaves());
    assert!(of(SmartMatch::All, &[&not_read]).finishing_leaves());
    assert!(!of(SmartMatch::All, &[&read, &pages]).finishing_leaves());
    assert!(!of(SmartMatch::All, &[&pages]).finishing_leaves());
    // With "any", another rule can keep the book.
    assert!(!of(SmartMatch::Any, &[&to_read, &pages]).finishing_leaves());
    assert!(of(SmartMatch::Any, &[&to_read, &not_read]).finishing_leaves());
    assert!(!of(SmartMatch::Any, &[]).finishing_leaves());
}

#[test]
fn counted_rules_leave_out_a_rule_that_is_not_complete() {
    let rules = SmartRules {
        matching: SmartMatch::Any,
        rules: vec![
            rule(SmartField::Status, SmartCondition::Is, "to-read"),
            rule(SmartField::Pages, SmartCondition::IsUnder, ""),
        ],
    };
    assert_eq!(rules.not_complete(), 1);
    assert!(!rules.can_save());
    let counted = rules.counted().unwrap();
    assert_eq!(counted.rules.len(), 1);
    assert_eq!(counted.matching, SmartMatch::Any);
    assert!(counted.can_save());
    assert_eq!(SmartRules::default().counted(), None);
    assert!(!SmartRules::default().can_save());
}

#[test]
fn names_compare_without_spaces_and_case_and_a_shelf_keeps_its_own_name() {
    let mine = SmartShelf {
        id: "a".into(),
        name: "Short reads".into(),
        ..SmartShelf::default()
    };
    let list = [mine];
    assert!(name_taken(" VICTORIAN ", ["Victorian"], &[], None));
    assert!(name_taken("short READS", [], &list, None));
    assert!(!name_taken("short READS", [], &list, Some("a")));
    assert!(!name_taken("Other", ["Victorian"], &list, None));
}

#[test]
fn a_rating_reads_in_stars() {
    assert_eq!(rating_words(2), "½ star");
    assert_eq!(rating_words(4), "1 star");
    assert_eq!(rating_words(14), "3½ stars");
    assert_eq!(rating_words(20), "5 stars");
    assert_eq!(rating_words(1), "¼ star");
    assert_eq!(rating_words(15), "3¾ stars");
}

/// A half star has a message of its own, whose plural counts the whole stars: French
/// writes "1½ étoile", Polish "4½ gwiazdki" (`smart-rating-stars-half`).
#[test]
fn a_half_star_counts_its_whole_stars() {
    assert_eq!(rating_words(6), "1½ stars");
    let half = |language, stars: &str, whole: i64| {
        ryn_text::texts_of(language).message_with(
            "smart-rating-stars-half",
            &[("stars", stars.into()), ("whole", whole.into())],
        )
    };
    assert_eq!(half("fr", "½", 0), "½ étoile");
    assert_eq!(half("fr", "1½", 1), "1½ étoile");
    assert_eq!(half("fr", "2½", 2), "2½ étoiles");
    assert_eq!(half("pl", "1½", 1), "1½\u{a0}gwiazdki");
    assert_eq!(half("pl", "4½", 4), "4½\u{a0}gwiazdki");
}
