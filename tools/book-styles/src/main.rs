//! `book-styles`: a page of Readwyn and a page of the browser, side by side, for each chapter of
//! the books of `corpus/book-styles.json`.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

mod browser;
mod compare;
mod describe;
mod list;
mod readwyn;

use std::path::{Path, PathBuf};
use std::time::Instant;

use list::Book;

const USAGE: &str = "usage: book-styles COMMAND [ID...]

  fetch [--accept] [ID...]  download the books of corpus/book-styles.json that are missing
                            into .tools/books/styles/, one at a time, and check each SHA-256;
                            --accept takes the new SHA-256 of a new release of a book, and
                            writes it to the list of the clone of the private repository
  describe EPUB...          print the styles of each book, for its line of the list
  readwyn [ID...]           each chapter in the view Scroll of the reader:
                            target/book-styles/ID/NNN.readwyn.png and chapters.json
  browser [ID...]           each chapter in headless Chrome (CHROME, else google-chrome):
                            target/book-styles/ID/NNN.browser.png and NNN.browser.json
  compare [ID...]           the crops of the styled elements for the reviewers:
                            target/book-styles/ID/review/
  check [ID...]             each chapter has its pair of images, of one width
  time [ID...]              the time of the render trees of all chapters (build_chapter)
  crop ID NNN TEXT          the part of the image of Readwyn of chapter NNN around the first
                            line with TEXT: target/book-styles/ID/NNN.crop.png

  Without an ID, a command takes every book of the list. An ID can also be the path of an
  EPUB file.";

fn out_root() -> PathBuf {
    list::repo().join("target/book-styles")
}

fn books(args: &[String]) -> Result<Vec<Book>, String> {
    let list = list::read_list()?;
    if args.is_empty() {
        return Ok(list);
    }
    args.iter()
        .map(|arg| {
            if let Some(book) = list.iter().find(|b| &b.id == arg) {
                return Ok(book.clone());
            }
            let path = Path::new(arg);
            if path.extension().is_some_and(|e| e == "epub") && path.exists() {
                let id = path
                    .file_stem()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_default();
                let file = path
                    .canonicalize()
                    .map_err(|e| e.to_string())?
                    .to_string_lossy()
                    .into_owned();
                return Ok(Book {
                    id,
                    source: "path".into(),
                    url: None,
                    file: Some(file),
                    sha256: String::new(),
                    licence: String::new(),
                    styles: Vec::new(),
                });
            }
            Err(format!("no book {arg}"))
        })
        .collect()
}

fn chosen(list: &[Book], ids: &[&String]) -> Result<Vec<Book>, String> {
    let unknown = ids.iter().find(|id| list.iter().all(|b| b.id != ***id));
    if let Some(id) = unknown {
        return Err(format!("no book {id}"));
    }
    Ok(list
        .iter()
        .filter(|b| ids.is_empty() || ids.contains(&&b.id))
        .cloned()
        .collect())
}

fn each(
    books: &[Book],
    what: &str,
    mut run: impl FnMut(&Book, &Path) -> Result<String, String>,
) -> Result<(), String> {
    let mut failed = Vec::new();
    for (n, book) in books.iter().enumerate() {
        let out = out_root().join(&book.id);
        let start = Instant::now();
        match run(book, &out) {
            Ok(note) => eprintln!(
                "{what} {}/{} {}: {note} ({:.1} s)",
                n + 1,
                books.len(),
                book.id,
                start.elapsed().as_secs_f32()
            ),
            Err(e) => {
                failed.push(book.id.as_str());
                eprintln!("{what} {}: FAILED: {e}", book.id);
            }
        }
    }
    eprintln!("{what}: {} books, {} failed", books.len(), failed.len());
    if failed.is_empty() {
        Ok(())
    } else {
        Err(format!("{what} failed for {}", failed.join(", ")))
    }
}

fn time(books: &[Book]) -> Result<(), String> {
    let mut total = 0.0f64;
    let mut chapters = 0;
    let mut failures = Vec::new();
    let images = std::env::temp_dir().join("book-styles-time");
    for book in books {
        let path = book.path()?;
        let doc = match ryn_reader::ReaderDoc::open(&path, &images) {
            Ok(doc) => doc,
            Err(e) => {
                failures.push(format!("{}: {}: {e}", book.id, path.display()));
                continue;
            }
        };
        for index in 0..doc.chapters().len() {
            let start = Instant::now();
            let chapter = doc.chapter(index);
            let elapsed = start.elapsed();
            if let Err(e) = chapter {
                failures.push(format!("{}: chapter {index}: {e}", book.id));
                continue;
            }
            total += elapsed.as_secs_f64();
            chapters += 1;
        }
    }
    println!("{chapters} chapters: {:.0} ms", total * 1000.0);
    if failures.is_empty() {
        Ok(())
    } else {
        Err(failures.join("\n"))
    }
}

fn run(args: &[String]) -> Result<(), String> {
    let (command, rest) = args.split_first().ok_or(USAGE)?;
    match command.as_str() {
        "fetch" => {
            let accept = rest.iter().any(|a| a == "--accept");
            let ids: Vec<&String> = rest.iter().filter(|a| *a != "--accept").collect();
            let list = list::read_list()?;
            let mut chosen = chosen(&list, &ids)?;
            let (failures, changed) = list::fetch(&mut chosen, accept)?;
            if changed {
                chosen.retain(|book| !list.contains(book));
                let written = list::write_changed(&chosen)?;
                eprintln!(
                    "{} books changed in {}: commit it in the private repository, write the \
                     commit hash to {}, and run `{}`",
                    chosen.len(),
                    written.display(),
                    ryn_test_rules::private::COMMIT_FILE,
                    ryn_test_rules::private::FETCH
                );
            }
            if failures.is_empty() {
                Ok(())
            } else {
                Err(failures.join("\n"))
            }
        }
        "describe" => {
            for path in rest {
                let styles = describe::describe(Path::new(path))?;
                println!(
                    "{path}\t{}",
                    serde_json::to_string(&styles).map_err(|e| e.to_string())?
                );
            }
            Ok(())
        }
        "readwyn" => each(&books(rest)?, "readwyn", |book, out| {
            readwyn::render_book(&book.path()?, out).map(|()| "done".into())
        }),
        "browser" => {
            let fonts = list::repo().join("crates/ryn-ui/assets/fonts");
            let script = browser::script(&browser::user_css(&fonts));
            let mut chrome = browser::Chrome::start()?;
            each(&books(rest)?, "browser", |_, out| {
                browser::render_book(&mut chrome, out, &script).map(|()| "done".into())
            })
        }
        "compare" => each(&books(rest)?, "compare", |_, out| {
            compare::compare_book(out).map(|n| format!("{n} crops"))
        }),
        "check" => {
            let mut problems = Vec::new();
            let mut pairs = 0;
            for book in books(rest)? {
                let out = out_root().join(&book.id);
                let Ok(text) = std::fs::read_to_string(out.join("chapters.json")) else {
                    problems.push(format!("{}: no chapters.json", book.id));
                    continue;
                };
                let record: readwyn::BookRecord =
                    serde_json::from_str(&text).map_err(|e| e.to_string())?;
                for chapter in &record.chapters {
                    let name = readwyn::chapter_name(chapter.index);
                    let width = |side: &str| {
                        image::image_dimensions(out.join(format!("{name}.{side}.png")))
                            .map(|(w, _)| w)
                            .ok()
                    };
                    match (width("readwyn"), width("browser")) {
                        (Some(a), Some(b)) if a == b => pairs += 1,
                        (a, b) => problems.push(format!(
                            "{} chapter {}: widths {a:?} and {b:?}",
                            book.id, chapter.index
                        )),
                    }
                }
            }
            println!("{pairs} pairs of one width");
            if problems.is_empty() {
                Ok(())
            } else {
                Err(problems.join("\n"))
            }
        }
        "crop" => {
            let [id, chapter, text] = rest else {
                return Err(USAGE.into());
            };
            let out = out_root().join(id);
            let path = readwyn::crop(&out, chapter, text)?;
            println!("{}", path.display());
            Ok(())
        }
        "time" => time(&books(rest)?),
        _ => Err(USAGE.to_owned()),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Err(e) = run(&args) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

#[cfg(test)]
#[path = "main_tests.rs"]
mod tests;
