//! `ryn-make-library --home HOME --work WORK [--sizes 10,100,1000,10000] [--genres] [--cover-width PIXELS] SOURCE...`
//! `ryn-make-library --home HOME --retag --sizes 3000`
//! `ryn-make-library --home HOME --reading-time --sizes 60000`
//! `ryn-make-library --home HOME --reading-time --library NAME [--until DATE]`
//! `ryn-make-library --home HOME --library NAME --finish TITLE=DATE...`
//!
//! Makes one test library of each size under the home folder HOME, from the book files
//! of each SOURCE (a book file, or a folder that is searched for EPUB, MOBI, AZW3, and
//! PRC files). WORK holds the EPUB 3 of each source; each run deletes `WORK/sources` and
//! `WORK/convert-home` first. `tools/readwyn-vm perf-libraries` runs it in the VM.
//! With `--genres`, each book gets a tag from the genres of the 3D
//! library and a page count around the median of that genre, so that the books fill its
//! sections and its shelves (`--retag` gives the tags and the page counts to the
//! libraries of HOME made without them); `--cover-width` makes the covers at most
//! that wide (`tools/readwyn-vm 3d-libraries`). `--reading-time` gives the libraries
//! of HOME three years of reading time in the reader, for reading stats. `--library NAME`
//! gives that time to the library NAME instead, up to the day before DATE (RFC 3339) with
//! `--until`. `--finish TITLE=DATE` (repeated) finishes the book TITLE of the library NAME at
//! DATE (RFC 3339), with a read that starts 12 days before.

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
