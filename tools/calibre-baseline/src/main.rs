fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "-h" || a == "--help") {
        println!("{}", ryn_pdf_baseline::USAGE);
        return;
    }
    let result = ryn_pdf_baseline::Options::parse(args).and_then(|o| ryn_pdf_baseline::run(&o));
    if let Err(error) = result {
        eprintln!("pdf-baseline: {error}");
        std::process::exit(1);
    }
}
