use super::*;

struct Fake;

impl PartialBackend for Fake {
    fn facets(&self, _library: &LibraryId) -> ApiResult<Facets> {
        Ok(Facets {
            total: 7,
            ..Facets::default()
        })
    }
}

#[test]
fn a_fake_gives_what_it_states_and_the_entry_gives_the_rest() {
    let fake: &dyn Backend = &Fake;
    let library = LibraryId("l".into());
    assert_eq!(fake.facets(&library).unwrap().total, 7);
    // The answer of an entry can use a method that the fake states.
    let filter = Filter::default();
    assert_eq!(fake.facets_for(&library, &filter).unwrap().total, 7);
    assert_eq!(fake.version(None).unwrap(), 0);
    assert!(!fake.sandboxed());
    assert_eq!(
        fake.compact(&library).unwrap_err().message,
        "The test fake does not answer compact."
    );
}
