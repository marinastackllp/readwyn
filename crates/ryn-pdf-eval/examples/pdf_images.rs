//! Writes each image that the pages draw, once for each placement, as PNG or JPEG files,
//! in drawing order, for checking the image decoder:
//! `cargo run -p ryn-pdf-eval --example pdf_images -- BOOK.pdf OUT FIRST LAST`.

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let data = std::fs::read(&args[0]).expect("the PDF");
    let out = std::path::Path::new(&args[1]);
    std::fs::create_dir_all(out).expect("the output folder");
    let first: usize = args.get(2).and_then(|a| a.parse().ok()).unwrap_or(0);
    let last: usize = args
        .get(3)
        .and_then(|a| a.parse().ok())
        .unwrap_or(usize::MAX);
    let doc = ryn_formats::pdf::PdfDocument::load(&data).expect("a PDF");
    let pages = doc.pages(8);
    let mut n = 0;
    for (index, page) in pages.iter().enumerate() {
        if index < first || index > last {
            continue;
        }
        for placed in &page.content.images {
            let name = format!("{index:04}-{n:03}");
            n += 1;
            match doc
                .image(page, &placed.source)
                .map(ryn_formats::pdf::PdfImage::into_pixels)
            {
                Ok(ryn_formats::pdf::PdfImage::Jpeg { data, .. }) => {
                    std::fs::write(out.join(format!("{name}.jpg")), data).unwrap();
                }
                Ok(ryn_formats::pdf::PdfImage::Pixels {
                    width,
                    height,
                    channels,
                    data,
                }) => {
                    let color = match channels {
                        1 => image::ColorType::L8,
                        2 => image::ColorType::La8,
                        3 => image::ColorType::Rgb8,
                        _ => image::ColorType::Rgba8,
                    };
                    image::save_buffer(
                        out.join(format!("{name}.png")),
                        &data,
                        width,
                        height,
                        color,
                    )
                    .unwrap();
                }
                // `into_pixels` leaves no indexed image.
                Ok(ryn_formats::pdf::PdfImage::Indexed { .. }) => {}
                Err(e) => println!("{name}: {e}"),
            }
        }
    }
}
