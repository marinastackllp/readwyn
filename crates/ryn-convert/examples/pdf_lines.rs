//! Prints the lines of PDF pages in reading order with their columns:
//! `cargo run -p ryn-convert --example pdf_lines -- BOOK.pdf [FIRST [LAST]]`.

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let bytes = std::fs::read(&args[0]).expect("the PDF");
    let first: usize = args.get(1).and_then(|a| a.parse().ok()).unwrap_or(0);
    let last: usize = args
        .get(2)
        .and_then(|a| a.parse().ok())
        .unwrap_or(usize::MAX - 1);
    print!(
        "{}",
        ryn_convert::pdf::dump_lines(&bytes, first, last).expect("a PDF")
    );
}
