//! Measures converted EPUBs of a PDF against its reference edition.
//!
//! Usage: `pdf-measure BOOK.pdf REFERENCE.epub OUTPUT.epub...`. Prints one JSON object of
//! measures per output, one per line.

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 3 {
        eprintln!("usage: pdf-measure BOOK.pdf REFERENCE.epub OUTPUT.epub...");
        std::process::exit(2);
    }
    let read = |path: &str| {
        std::fs::read(path).unwrap_or_else(|e| {
            eprintln!("{path}: {e}");
            std::process::exit(1);
        })
    };
    let mut reference = ryn_pdf_eval::Reference::load(&read(&args[0]), &read(&args[1]))
        .unwrap_or_else(|e| {
            eprintln!("{e}");
            std::process::exit(1);
        });
    for output in &args[2..] {
        match reference.measure(&read(output)) {
            Ok(measures) => println!("{}", serde_json::to_string(&measures).unwrap()),
            Err(e) => {
                eprintln!("{output}: {e}");
                std::process::exit(1);
            }
        }
    }
}
