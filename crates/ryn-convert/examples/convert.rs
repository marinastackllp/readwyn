//! Converts one file: `cargo run -p ryn-convert --example convert -- IN OUT`.

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (input, output) = (&args[1], &args[2]);
    match ryn_convert::convert_file(std::path::Path::new(input)) {
        Ok(c) => {
            std::fs::write(output, &c.epub).expect("write");
            eprintln!("{:?} {} bytes {:?}", c.kind, c.epub.len(), c.notes);
        }
        Err(e) => {
            eprintln!("error: {e}");
            std::process::exit(1);
        }
    }
}
