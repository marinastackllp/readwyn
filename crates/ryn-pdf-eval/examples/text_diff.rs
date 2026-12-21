//! Compares the words of a converted EPUB with the words of a plain text file (for
//! example `pdftotext` output), ignoring order changes of whole blocks no better than the
//! measure does: `cargo run -p ryn-pdf-eval --example text_diff -- OUT.epub TEXT.txt`.
//! Prints the word error rate and the most common substitutions.

use std::collections::HashMap;

use unicode_segmentation::UnicodeSegmentation;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let epub = std::fs::read(&args[0]).expect("the EPUB");
    let text = std::fs::read_to_string(&args[1]).expect("the text");
    let ours = ryn_convert::inspect::epub_structure(&epub)
        .expect("an EPUB")
        .inspection
        .text;
    let mut ids: HashMap<String, u32> = HashMap::new();
    let mut names: Vec<String> = Vec::new();
    let mut words = |t: &str| -> Vec<u32> {
        t.unicode_words()
            .map(|w| {
                let n = ids.len() as u32;
                *ids.entry(w.to_owned()).or_insert_with(|| {
                    names.push(w.to_owned());
                    n
                })
            })
            .collect()
    };
    let a = words(&text);
    let b = words(&ours);
    let alignment = ryn_pdf_eval::align::align(&a, &b);
    let mut subs: HashMap<(u32, u32), usize> = HashMap::new();
    let mut deleted: HashMap<u32, usize> = HashMap::new();
    for (i, x) in alignment.reference.iter().enumerate() {
        match x {
            ryn_pdf_eval::align::Aligned::Substitute(j) => {
                *subs.entry((a[i], b[*j])).or_default() += 1
            }
            ryn_pdf_eval::align::Aligned::Delete => *deleted.entry(a[i]).or_default() += 1,
            _ => {}
        }
    }
    println!(
        "words {} vs {}, edits {} ({:.2}%)",
        a.len(),
        b.len(),
        alignment.edits,
        100.0 * alignment.edits as f64 / a.len().max(1) as f64
    );
    let mut s: Vec<_> = subs.into_iter().collect();
    s.sort_by_key(|x| std::cmp::Reverse(x.1));
    for ((x, y), n) in s.iter().take(15) {
        println!(
            "  {n:5} {:?} -> {:?}",
            names[*x as usize], names[*y as usize]
        );
    }
    let mut d: Vec<_> = deleted.into_iter().collect();
    d.sort_by_key(|x| std::cmp::Reverse(x.1));
    println!(
        "  missing: {}",
        d.iter()
            .take(15)
            .map(|(w, n)| format!("{}×{n}", names[*w as usize]))
            .collect::<Vec<_>>()
            .join(" ")
    );
}
