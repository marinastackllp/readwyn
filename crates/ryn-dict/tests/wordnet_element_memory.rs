//! The memory of the install of a hostile WN-LMF file: an element of a million forms, links, or
//! relations takes the memory of the bounds of its lists, not the memory of a million
//! built items, and the senses of one entry take the memory of one record. The test binary
//! counts the bytes that it holds with its own allocator, so it has only this test.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

use ryn_dict::Dictionary;
use ryn_dict::wordnet::WordNet;

/// The bytes that the test holds now, and the most that it held since the last reset.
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

/// The most bytes that the install of `file` held above what the test held before it.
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

/// A WN-LMF file of one hostile element: `items` items of `item` after `prefix`, then
/// `suffix`, then a good entry of "zoo" and the synsets.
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

/// A file whose entry "many" has 1,000 senses of the ID `shared`, and `synsets` synsets with
/// that ID and `definition`.
fn file_of_a_shared_synset(synsets: usize, definition: &str) -> Vec<u8> {
    let synset = format!(r#"<Synset id="shared"><Definition>{definition}</Definition></Synset>"#);
    let entry = format!(
        r#"<LexicalEntry id="many"><Lemma writtenForm="many" partOfSpeech="n"/>{}</LexicalEntry>{}"#,
        r#"<Sense id="many-1" synset="shared"/>"#.repeat(1000),
        synset.repeat(synsets)
    );
    file(&entry, "", 0, "")
}

/// Installs `data` and checks that it takes the buffers of the reader and the caches of SQLite,
/// far less than a list of a million items (a list of a million kept texts takes over 50 MB).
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
    // 2 million pairs of a sense and a synset with one ID: a list of them takes over 90 MB.
    install_takes_little_memory(file_of_a_shared_synset(2_000, "x"));
    // 1,000 senses of one long definition: 60 MB of text.
    install_takes_little_memory(file_of_a_shared_synset(1, &"x".repeat(60 << 10)));
    // A million items: their list of kept texts takes some 56 MB, far over the bound of
    // 32 MB below. 2 million items took twice the time and proved nothing more.
    const ITEMS: usize = 1_000_000;
    let cases = [
        // A million irregular forms of one entry.
        (
            r#"<LexicalEntry id="a"><Lemma writtenForm="a" partOfSpeech="n"/>"#,
            r#"<Form writtenForm="a-form-of-thirty-two-characters"/>"#,
            r#"<Sense id="a-1" synset="park"/></LexicalEntry>"#,
        ),
        // A million links of one sense.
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
