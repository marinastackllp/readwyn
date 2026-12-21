//! Prints the text spans of PDF pages, for debugging the PDF converter.
//!
//! Usage: `cargo run -p ryn-convert --example pdf_spans -- BOOK.pdf [FIRST [LAST]]`.

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let data = std::fs::read(&args[0]).expect("the PDF");
    let doc = ryn_formats::pdf::PdfDocument::load(&data).expect("a PDF");
    let pages = doc.pages(8);
    let first: usize = args.get(1).and_then(|a| a.parse().ok()).unwrap_or(0);
    let last: usize = args.get(2).and_then(|a| a.parse().ok()).unwrap_or(first);
    println!("producer: {:?}, pages: {}", doc.producer(), pages.len());
    for (index, page) in pages.iter().enumerate().take(last + 1).skip(first) {
        let c = &page.content;
        println!(
            "=== page {index} ({:.0} x {:.0}), {} images, {} rules, {} links",
            c.width,
            c.height,
            c.images.len(),
            c.rules.len(),
            page.links.len()
        );
        for s in &c.spans {
            println!(
                "{:7.1} {:7.1}-{:7.1} {:5.1} r{} {}{}{} {:<22} | {}",
                s.baseline,
                s.x0,
                s.x1,
                s.size,
                s.rotation,
                if s.face.bold { "B" } else { "-" },
                if s.face.italic { "I" } else { "-" },
                if s.invisible { "V" } else { "-" },
                s.face.name.chars().take(22).collect::<String>(),
                s.text
            );
        }
        for i in &c.images {
            println!(
                "image {:?} {:.0},{:.0}-{:.0},{:.0}",
                i.source, i.x0, i.y0, i.x1, i.y1
            );
        }
        for l in &page.links {
            println!(
                "link {:.0},{:.0}-{:.0},{:.0} {:?}",
                l.x0, l.y0, l.x1, l.y1, l.target
            );
        }
    }
}
