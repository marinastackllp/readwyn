use super::*;

fn ids(text: &str) -> Vec<u32> {
    text.split_whitespace()
        .map(|w| {
            w.bytes()
                .fold(0u32, |h, b| h.wrapping_mul(31).wrapping_add(u32::from(b)))
        })
        .collect()
}

#[test]
fn counts_substitutions_deletions_and_insertions() {
    let a = ids("the cat sat on the mat");
    assert_eq!(align(&a, &a).edits, 0);
    assert_eq!(align(&a, &ids("the cat sat on a mat")).edits, 1);
    assert_eq!(align(&a, &ids("the cat on the mat")).edits, 1);
    assert_eq!(align(&a, &ids("the black cat sat on the mat")).edits, 1);
    assert_eq!(align(&a, &ids("")).edits, 6);
    assert_eq!(align(&ids(""), &a).edits, 6);
    let alignment = align(&a, &ids("cat sat on the mat today"));
    assert_eq!(alignment.edits, 2);
    assert_eq!(alignment.reference[0], Aligned::Delete);
    assert_eq!(alignment.reference[1], Aligned::Match(0));
}

#[test]
fn anchors_unique_words_in_long_texts() {
    let reference: Vec<u32> = (0..50_000)
        .map(|i| i % 7 + if i % 100 == 0 { 1000 + i } else { 0 })
        .collect();
    let mut output = reference.clone();
    output.insert(25_000, 99);
    output.remove(40_000);
    let alignment = align(&reference, &output);
    assert_eq!(alignment.edits, 2);
    assert_eq!(alignment.matched(0), Some(0));
    assert_eq!(alignment.matched(30_000), Some(30_001));
}

#[test]
fn a_moved_unique_word_costs_two_edits() {
    // "248" is unique, but it moved: a true edit distance deletes and inserts it.
    // A page number that the reference has inside a word, and the output at another
    // place: the unique "248" must not anchor the alignment.
    let reference = ids("und die der und Hut und die der rich pg 248 tigen und die der und");
    let output = ids("und die 248 der und Hut und die der richtigen und die der und");
    let mut exact = Alignment {
        reference: vec![Aligned::Delete; reference.len()],
        edits: 0,
    };
    levenshtein(&reference, &output, 0, 0, &mut exact);
    assert_eq!(align(&reference, &output).edits, exact.edits);
}

#[test]
fn a_moved_heading_in_a_long_text_costs_its_words_twice() {
    // 8,000 words: too many for one table. Four words move from after a block of
    // 300 words to before it.
    let text: Vec<String> = (0..8000).map(|i| format!("w{}", i % 3000)).collect();
    let mut reference: Vec<String> = text.clone();
    reference.extend((0..300).map(|i| format!("entry{i} x")));
    reference.extend(["FIN", "DE", "LA", "TABLE"].map(String::from));
    reference.extend(text.clone());
    let mut output: Vec<String> = text.clone();
    output.extend(["FIN", "DE", "LA", "TABLE"].map(String::from));
    output.extend((0..300).map(|i| format!("entry{i} x")));
    output.extend(text);
    let a = ids(&reference.join(" "));
    let b = ids(&output.join(" "));
    assert_eq!(align(&a, &b).edits, 8);
}

#[test]
fn finds_the_longest_increasing_chain() {
    assert_eq!(
        longest_increasing(&[(0, 3), (1, 1), (2, 2), (3, 0), (4, 4)]),
        [(1, 1), (2, 2), (4, 4)]
    );
}
