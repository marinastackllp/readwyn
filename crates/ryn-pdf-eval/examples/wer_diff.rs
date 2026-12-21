//! Shows where an output differs from the reference text:
//! `cargo run -p ryn-pdf-eval --example wer_diff -- REFERENCE.epub OUTPUT.epub [HUNKS]`.

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let reference = std::fs::read(&args[0]).expect("the reference EPUB");
    let output = std::fs::read(&args[1]).expect("the output EPUB");
    let hunks = args.get(2).and_then(|h| h.parse().ok()).unwrap_or(20);
    print!(
        "{}",
        ryn_pdf_eval::diff_report(&reference, &output, hunks).expect("a report")
    );
}
