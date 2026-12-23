use std::path::PathBuf;

fn book_files(path: PathBuf, out: &mut Vec<PathBuf>) {
    if path.is_dir() {
        let mut entries: Vec<PathBuf> = std::fs::read_dir(&path)
            .map(|d| d.filter_map(|e| e.ok().map(|e| e.path())).collect())
            .unwrap_or_default();
        entries.sort();
        for entry in entries {
            book_files(entry, out);
        }
    } else if path.extension().and_then(|e| e.to_str()).is_some_and(|e| {
        matches!(
            e.to_ascii_lowercase().as_str(),
            "epub" | "mobi" | "azw3" | "prc"
        )
    }) {
        out.push(path);
    }
}

fn main() {
    let mut home = None;
    let mut work = None;
    let mut sizes = vec![10, 100, 1000, 10_000];
    let mut files = Vec::new();
    let mut options = ryn_make_library::Options::default();
    let mut retag = false;
    let mut reading_time = false;
    let mut library: Option<String> = None;
    let mut until: Option<String> = None;
    let mut finishes: Vec<(String, String)> = Vec::new();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--home" => home = args.next().map(PathBuf::from),
            "--work" => work = args.next().map(PathBuf::from),
            "--genres" => options.genres = true,
            "--retag" => retag = true,
            "--reading-time" => reading_time = true,
            "--library" => library = args.next(),
            "--until" => until = args.next(),
            "--finish" => {
                let spec = args.next().unwrap_or_default();
                let (title, at) = spec
                    .rsplit_once('=')
                    .unwrap_or_else(|| panic!("--finish takes TITLE=DATE, not {spec}"));
                finishes.push((title.to_owned(), at.to_owned()));
            }
            "--cover-width" => {
                options.cover_width = args.next().and_then(|w| w.parse().ok());
            }
            "--sizes" => {
                sizes = args
                    .next()
                    .unwrap_or_default()
                    .split(',')
                    .map(|s| s.trim().parse().expect("a size is a number"))
                    .collect()
            }
            _ => book_files(PathBuf::from(arg), &mut files),
        }
    }
    if let (false, Some(home), Some(name)) = (finishes.is_empty(), &home, &library) {
        match ryn_make_library::finish_books(home, name, &finishes) {
            Ok(n) => println!("{name}: {n} books finished"),
            Err(error) => {
                eprintln!("ryn-make-library: {error}");
                std::process::exit(1);
            }
        }
        return;
    }
    if let (true, Some(home), Some(name)) = (reading_time, &home, &library) {
        let to = until.as_deref().unwrap_or(ryn_make_library::READING_TO);
        match ryn_make_library::add_reading_time_between(
            home,
            name,
            ryn_make_library::READING_FROM,
            to,
        ) {
            Ok(n) => println!("{name}: {n} sessions"),
            Err(error) => {
                eprintln!("ryn-make-library: {error}");
                std::process::exit(1);
            }
        }
        return;
    }
    if let (true, Some(home)) = (reading_time, &home) {
        for &size in &sizes {
            match ryn_make_library::add_reading_time(home, size) {
                Ok(n) => println!("{}: {n} sessions", ryn_make_library::library_name(size)),
                Err(error) => {
                    eprintln!("ryn-make-library: {error}");
                    std::process::exit(1);
                }
            }
        }
        return;
    }
    if let (true, Some(home)) = (retag, &home) {
        for &size in &sizes {
            match ryn_make_library::retag(home, size) {
                Ok(n) => println!("{}: {n} books tagged", ryn_make_library::library_name(size)),
                Err(error) => {
                    eprintln!("ryn-make-library: {error}");
                    std::process::exit(1);
                }
            }
        }
        return;
    }
    let (Some(home), Some(work)) = (home, work) else {
        eprintln!(
            "usage: ryn-make-library --home HOME --work WORK [--sizes 10,100,1000,10000] [--genres] [--cover-width PIXELS] SOURCE..."
        );
        std::process::exit(2);
    };
    let run = || -> Result<(), String> {
        let sources = ryn_make_library::prepare_sources(&files, &work)?;
        eprintln!("{} source books", sources.len());
        for library in ryn_make_library::make_libraries_with(&home, &sources, &sizes, options)? {
            println!("{}\t{}", library.id, library.name);
        }
        Ok(())
    };
    if let Err(error) = run() {
        eprintln!("ryn-make-library: {error}");
        std::process::exit(1);
    }
}
