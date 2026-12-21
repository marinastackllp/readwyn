#[path = "../support/mod.rs"]
mod support;

use std::sync::Arc;

use ryn_api::calls::*;
use ryn_api::{Lookup, Reading};
use ryn_core::{Core, Services};
use support::Env;

struct OneWord;

impl ryn_dict::Dictionary for OneWord {
    fn name(&self) -> &str {
        "One word"
    }

    fn look_up(&self, paragraph: &str, position: usize) -> Option<Lookup> {
        let start = paragraph.find("wadded")?;
        (start..start + 6).contains(&position).then(|| Lookup {
            source: "One word".into(),
            readings: vec![Reading {
                text: "wadded".into(),
                start: start as u32,
                end: start as u32 + 6,
                entry: None,
                saved: false,
            }],
            sources: Vec::new(),
        })
    }

    fn entry(&self, _term: &str) -> Option<ryn_api::Entry> {
        None
    }
}

fn core(env: &Env, dictionary: Option<Arc<dyn ryn_dict::Dictionary>>) -> Core {
    let dictionaries = ryn_dict::Dictionaries::new(dictionary.into_iter().collect());
    Core::new(
        env.paths.clone(),
        Services {
            clock: Arc::new(ryn_store::SystemClock),
            secrets: env.secrets.clone(),
            http: env.http.clone(),
            metadata_sources: Vec::new(),
            sync_services: Vec::new(),
            dictionaries,
            speaker: Arc::new(ryn_speech::Silent),
        },
    )
    .unwrap()
}

#[test]
fn a_lookup_asks_the_dictionary_with_the_paragraph_and_the_position() {
    let env = Env::new();
    let core = core(&env, Some(Arc::new(OneWord)));
    let paragraph = "the quickest of us walk about well wadded with stupidity";
    let lookup = core.look_up(paragraph, 37).unwrap().expect("a lookup");
    assert_eq!(lookup.source, "One word");
    assert_eq!(lookup.readings[0].text, "wadded");
    assert_eq!((lookup.readings[0].start, lookup.readings[0].end), (35, 41));
    assert_eq!(core.look_up(paragraph, 2).unwrap(), None);
}

#[test]
fn without_a_dictionary_a_lookup_has_the_word_and_says_that_no_dictionary_is_ready() {
    let env = Env::new();
    let core = core(&env, None);
    let lookup = core.look_up("well wadded", 6).unwrap().expect("the word");
    assert!(lookup.no_dictionary());
    assert_eq!(lookup.readings.len(), 1);
    assert_eq!(lookup.readings[0].text, "wadded");
    assert_eq!(lookup.readings[0].entry, None);
    assert_eq!(core.look_up("well wadded", 4).unwrap(), None);
}
