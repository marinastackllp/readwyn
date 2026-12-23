//! The allocator of this binary counts the bytes that it holds, so the binary has only this test.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

use ryn_dict::Dictionary;
use ryn_dict::wordnet::WordNet;

static HELD: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

struct Counting;

fn grew(by: usize) {
    let held = HELD.fetch_add(by, Ordering::SeqCst) + by;
    PEAK.fetch_max(held, Ordering::SeqCst);
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let block = unsafe { System.alloc(layout) };
        if !block.is_null() {
            grew(layout.size());
        }
        block
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let block = unsafe { System.alloc_zeroed(layout) };
        if !block.is_null() {
            grew(layout.size());
        }
        block
    }

    unsafe fn dealloc(&self, block: *mut u8, layout: Layout) {
        unsafe { System.dealloc(block, layout) };
        HELD.fetch_sub(layout.size(), Ordering::SeqCst);
    }

    unsafe fn realloc(&self, block: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let moved = unsafe { System.realloc(block, layout, new_size) };
        if !moved.is_null() {
            HELD.fetch_sub(layout.size(), Ordering::SeqCst);
            grew(new_size);
        }
        moved
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

fn peak_of_install(dictionary: &WordNet, file: &[u8]) -> usize {
    let before = HELD.load(Ordering::SeqCst);
    PEAK.store(before, Ordering::SeqCst);
    dictionary
        .offline()
        .expect("Open English WordNet is downloaded")
        .install(&mut &file[..])
        .unwrap();
    PEAK.load(Ordering::SeqCst) - before
}

fn file(prefix: &str, item: &str, items: usize, suffix: &str) -> Vec<u8> {
    let mut data = Vec::with_capacity(prefix.len() + item.len() * items + 1000);
    data.extend_from_slice(
        br#"<?xml version="1.0" encoding="UTF-8"?>
<LexicalResource><Lexicon id="t" language="en">"#,
    );
    data.extend_from_slice(prefix.as_bytes());
    for _ in 0..items {
        data.extend_from_slice(item.as_bytes());
    }
    data.extend_from_slice(suffix.as_bytes());
    data.extend_from_slice(
        br#"<LexicalEntry id="zoo"><Lemma writtenForm="zoo" partOfSpeech="n"/><Sense id="zoo-1" synset="park"/></LexicalEntry>
<Synset id="park"><Definition>a park of animals</Definition></Synset>
<Synset id="big">"#,
    );
    if prefix.is_empty() {
        for _ in 0..items {
            data.extend_from_slice(br#"<SynsetRelation relType="hyponym" target="park"/>"#);
        }
    }
    data.extend_from_slice(
        b"<Definition>a big set</Definition></Synset></Lexicon></LexicalResource>\n",
    );
    data
}

fn file_of_a_shared_synset(synsets: usize, definition: &str) -> Vec<u8> {
    let synset = format!(r#"<Synset id="shared"><Definition>{definition}</Definition></Synset>"#);
    let entry = format!(
        r#"<LexicalEntry id="many"><Lemma writtenForm="many" partOfSpeech="n"/>{}</LexicalEntry>{}"#,
        r#"<Sense id="many-1" synset="shared"/>"#.repeat(1000),
        synset.repeat(synsets)
    );
    file(&entry, "", 0, "")
}

fn install_takes_little_memory(data: Vec<u8>) {
    let file_bytes = data.len();
    let dir = tempfile::tempdir().unwrap();
    let dictionary = WordNet::new(dir.path());
    let peak = peak_of_install(&dictionary, &data);
    drop(data);
    assert!(
        peak < 32 << 20,
        "the install of a file of {file_bytes} bytes held {peak} bytes"
    );
    let entry = dictionary.entry("zoo").expect("the good entry of zoo");
    assert_eq!(entry.parts[0].senses[0].text, "a park of animals");
}

#[test]
fn sec_a_hostile_file_takes_the_memory_of_the_bounds() {
    install_takes_little_memory(file_of_a_shared_synset(2_000, "x"));
    install_takes_little_memory(file_of_a_shared_synset(1, &"x".repeat(60 << 10)));
    // A list of a million kept texts takes some 56 MB, far over the bound of 32 MB below.
    const ITEMS: usize = 1_000_000;
    let cases = [
        (
            r#"<LexicalEntry id="a"><Lemma writtenForm="a" partOfSpeech="n"/>"#,
            r#"<Form writtenForm="a-form-of-thirty-two-characters"/>"#,
            r#"<Sense id="a-1" synset="park"/></LexicalEntry>"#,
        ),
        (
            r#"<LexicalEntry id="b"><Lemma writtenForm="b" partOfSpeech="n"/><Sense id="b-0" synset="park">"#,
            r#"<SenseRelation relType="derivation" target="a-target-of-thirty-characters"/>"#,
            r#"</Sense></LexicalEntry>"#,
        ),
        // A million relations of one synset.
        ("", "", ""),
    ];
    for (prefix, item, suffix) in cases {
        install_takes_little_memory(file(prefix, item, ITEMS, suffix));
    }
}
