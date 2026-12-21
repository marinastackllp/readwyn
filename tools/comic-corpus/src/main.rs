//! `ryn-make-comics`: makes the five archives of `corpus/comics/` again, in the clone of the
//! private repository, and prints the size of each file of the folder.
//! `corpus/comics/README.md` there tells how.

fn main() {
    let root = ryn_test_rules::tree::tool_root();
    let clone = ryn_test_rules::private::clone_folder(&root).unwrap_or_else(|error| {
        eprintln!("make-comics: {error}");
        std::process::exit(1)
    });
    let maker = ryn_make_comics::Maker::new(&root, &clone);
    let result = tempfile::tempdir()
        .map_err(|e| e.to_string())
        .and_then(|work| maker.make(work.path()));
    if let Err(error) = result {
        eprintln!("make-comics: {error}");
        std::process::exit(1);
    }
    let mut names: Vec<_> = std::fs::read_dir(&maker.out)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    for name in names {
        let size = std::fs::metadata(maker.out.join(&name)).map_or(0, |m| m.len());
        println!("{size:>9}  corpus/comics/{name}");
    }
}
