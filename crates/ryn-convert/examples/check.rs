//! Converts files and compares the original with the result:
//! `cargo run -p ryn-convert --example check -- FILE...`.

use ryn_convert::inspect;

fn first_difference(a: &str, b: &str) -> Option<(usize, String, String)> {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let i = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    if i == a.len() && i == b.len() {
        return None;
    }
    let show = |v: &[char]| {
        v[i.saturating_sub(40)..(i + 40).min(v.len())]
            .iter()
            .collect()
    };
    Some((i, show(&a), show(&b)))
}

fn main() {
    let dir = std::env::temp_dir().join("ryn-check");
    std::fs::create_dir_all(&dir).unwrap();
    for (n, path) in std::env::args().skip(1).enumerate() {
        let bytes = std::fs::read(&path).unwrap();
        println!("== {path}");
        let conversion = match ryn_convert::convert(&bytes) {
            Ok(c) => c,
            Err(e) => {
                println!("convert: {e}");
                continue;
            }
        };
        let out = dir.join(format!("{n}.epub"));
        std::fs::write(&out, &conversion.epub).unwrap();
        let original = inspect::original(&bytes).unwrap();
        let converted = inspect::epub(&out).unwrap();
        match first_difference(&original.text, &converted.text) {
            None => println!("text: equal ({} chars)", original.text.chars().count()),
            Some((i, a, b)) => {
                println!("text: differs at {i}\n  original:  {a:?}\n  converted: {b:?}")
            }
        }
        let missing_links: Vec<_> = original
            .links
            .iter()
            .filter(|l| !converted.links.contains(l))
            .collect();
        println!(
            "links: {} original, {} missing {:?}",
            original.links.len(),
            missing_links.len(),
            &missing_links[..missing_links.len().min(5)]
        );
        let missing_toc: Vec<_> = original
            .toc
            .iter()
            .filter(|t| !converted.toc.contains(t))
            .collect();
        println!(
            "toc: {} original, {} missing {:?}",
            original.toc.len(),
            missing_toc.len(),
            &missing_toc[..missing_toc.len().min(5)]
        );
        let missing_images = original
            .images
            .iter()
            .filter(|i| !converted.images.contains(i))
            .count();
        println!(
            "images: {} original, {} missing; cover equal: {}",
            original.images.len(),
            missing_images,
            original.cover == converted.cover
        );
    }
}
