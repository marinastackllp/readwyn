//! Prints the outline of a PDF with its destinations and the first lines there:
//! `cargo run -p ryn-pdf-eval --example pdf_outline -- BOOK.pdf`.

fn main() {
    let path = std::env::args().nth(1).expect("a PDF");
    let doc = ryn_formats::pdf::PdfDocument::load(&std::fs::read(path).unwrap()).unwrap();
    let pages = doc.pages(8);
    let mut stack: Vec<(usize, ryn_formats::pdf::OutlineItem)> =
        doc.outline().into_iter().rev().map(|i| (0, i)).collect();
    while let Some((depth, item)) = stack.pop() {
        stack.extend(item.children.iter().rev().cloned().map(|c| (depth + 1, c)));
        let page = item.destination.as_ref().and_then(|d| pages.get(d.page));
        let first = page.and_then(|p| {
            let top = item.destination.as_ref().unwrap().top.unwrap_or(f64::MIN);
            p.content
                .spans
                .iter()
                .filter(|s| s.baseline >= top)
                .min_by(|a, b| a.baseline.total_cmp(&b.baseline))
                .map(|s| format!("{:.0}: {}", s.baseline, s.text))
        });
        println!(
            "{}{:?} -> {:?} (height {:?}) | {:?}",
            "  ".repeat(depth),
            item.title,
            item.destination,
            page.map(|p| p.content.height),
            first
        );
    }
}
