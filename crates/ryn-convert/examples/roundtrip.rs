//! Compares the conversion of writer outputs with the source EPUB:
//! `cargo run -p ryn-convert --example roundtrip -- SOURCE.epub OUTPUT...`.

use ryn_convert::inspect;

fn first_difference(a: &str, b: &str) -> Option<(usize, String, String)> {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let i = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    if i == a.len() && i == b.len() {
        return None;
    }
    let show = |v: &[char]| {
        v[i.saturating_sub(60)..(i + 60).min(v.len())]
            .iter()
            .collect()
    };
    Some((i, show(&a), show(&b)))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let source = inspect::epub(std::path::Path::new(&args[0])).unwrap();
    let dir = std::env::temp_dir().join("ryn-roundtrip");
    std::fs::create_dir_all(&dir).unwrap();
    for (n, path) in args[1..].iter().enumerate() {
        println!("== {path}");
        let bytes = std::fs::read(path).unwrap();
        let conversion = match ryn_convert::convert(&bytes) {
            Ok(c) => c,
            Err(e) => {
                println!("convert: {e}");
                continue;
            }
        };
        let out = dir.join(format!("{n}.epub"));
        std::fs::write(&out, &conversion.epub).unwrap();
        let converted = inspect::epub(&out).unwrap();
        println!("kind {:?}, notes {:?}", conversion.kind, conversion.notes);
        match first_difference(&source.text, &converted.text) {
            None => println!("text: equal ({} chars)", source.text.chars().count()),
            Some((i, a, b)) => println!(
                "text: differs at {i} (source {} chars, converted {} chars)\n  source:    {a:?}\n  converted: {b:?}",
                source.text.chars().count(),
                converted.text.chars().count()
            ),
        }
        println!(
            "links: source {}, converted {}; toc: source {}, converted {}; images: source {}, converted {}",
            source.links.len(),
            converted.links.len(),
            source.toc.len(),
            converted.toc.len(),
            source.images.len(),
            converted.images.len()
        );
    }
}
