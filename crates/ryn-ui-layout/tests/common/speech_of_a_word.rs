use super::*;

pub fn with_two_readings() -> Fake {
    let reading = |text: &str| Reading {
        text: text.into(),
        start: 0,
        end: text.len() as u32,
        entry: Some(Entry {
            headword: text.into(),
            ..Entry::default()
        }),
        saved: false,
    };
    let lookup = |source: &str| Lookup {
        source: source.into(),
        sources: vec!["Open English WordNet".into(), "Webster 1913".into()],
        readings: vec![reading("Some discouragement"), reading("Some")],
    };
    let mut fake = two_books();
    fake.lookup = Some(lookup("Open English WordNet"));
    fake.picked_lookup = Some(lookup("Webster 1913"));
    fake
}
