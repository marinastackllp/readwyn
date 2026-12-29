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

const HELD_AT_MOST: usize = 8 << 20;

fn file(hostile: &str) -> Vec<u8> {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<LexicalResource><Lexicon id="t" language="en">{hostile}
<LexicalEntry id="zoo"><Lemma writtenForm="zoo" partOfSpeech="n"/><Sense id="zoo-1" synset="park"/></LexicalEntry>
<Synset id="park"><Definition>a park of animals</Definition></Synset>
</Lexicon></LexicalResource>
"#
    )
    .into_bytes()
}

fn a_shared_synset(synsets: usize, definition: &str) -> String {
    let synset = format!(r#"<Synset id="shared"><Definition>{definition}</Definition></Synset>"#);
    format!(
        r#"<LexicalEntry id="many"><Lemma writtenForm="many" partOfSpeech="n"/>{}</LexicalEntry>{}"#,
        r#"<Sense id="many-1" synset="shared"/>"#.repeat(1000),
        synset.repeat(synsets)
    )
}

#[test]
fn sec_a_hostile_file_takes_the_memory_of_the_bounds() {
    // The texts of one list are 16 MiB.
    const TEXTS: usize = 4096;
    let text = "a".repeat(4 << 10);
    let forms = format!(r#"<Form writtenForm="{text}"/>"#).repeat(TEXTS);
    let relations =
        format!(r#"<SenseRelation relType="derivation" target="{text}"/>"#).repeat(TEXTS);
    let synset_relations =
        format!(r#"<SynsetRelation relType="hyponym" target="{text}"/>"#).repeat(TEXTS);
    let cases = [
        ("300 synsets of one ID", a_shared_synset(300, "x")),
        (
            "1000 senses of one long definition",
            a_shared_synset(1, &"x".repeat(60 << 10)),
        ),
        (
            "the forms of one word",
            format!(
                r#"<LexicalEntry id="a"><Lemma writtenForm="a" partOfSpeech="n"/>{forms}<Sense id="a-1" synset="park"/></LexicalEntry>"#
            ),
        ),
        (
            "the relations of one sense",
            format!(
                r#"<LexicalEntry id="b"><Lemma writtenForm="b" partOfSpeech="n"/><Sense id="b-0" synset="park">{relations}</Sense></LexicalEntry>"#
            ),
        ),
        (
            "the relations of one synset",
            format!(
                r#"<Synset id="big">{synset_relations}<Definition>a big set</Definition></Synset>"#
            ),
        ),
    ];
    for (name, hostile) in cases {
        let data = file(&hostile);
        let dir = tempfile::tempdir().unwrap();
        let dictionary = WordNet::new(dir.path());
        let peak = peak_of_install(&dictionary, &data);
        assert!(peak < HELD_AT_MOST, "{name}: the install held {peak} bytes");
        let entry = dictionary.entry("zoo").expect("the good entry of zoo");
        assert_eq!(entry.parts[0].senses[0].text, "a park of animals", "{name}");
    }
}
