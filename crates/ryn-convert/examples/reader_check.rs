fn main() {
    for path in std::env::args().skip(1) {
        let images = std::env::temp_dir().join("ryn-reader-check");
        std::fs::create_dir_all(&images).unwrap();
        match ryn_reader::ReaderDoc::open(std::path::Path::new(&path), &images) {
            Ok(doc) => {
                let failed = (0..doc.chapters().len())
                    .filter(|&i| doc.chapter(i).is_err())
                    .count();
                println!("{path}: {} chapters, {failed} failed", doc.chapters().len());
            }
            Err(e) => println!("{path}: does not open: {e}"),
        }
    }
}
