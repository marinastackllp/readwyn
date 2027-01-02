use super::tests::{positions, repo};
use regex::Regex;
use skrifa::raw::{FontRef, TableProvider};

/// A window of 320 px, without the side padding of `.sheet` (18 px on each side).
const ROOM: f64 = 320.0 - 2.0 * 18.0;
/// The `letter-spacing` of `h1` in `site/static/css/site.css`, in em.
const SPACING: f64 = -0.024;

fn read(path: &std::path::Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn smallest_size(css: &str, class: &str) -> f64 {
    let rule = format!(r"\.{class} h1[^{{}}]*\{{ font-size: (?:clamp\()?([0-9.]+)px");
    let sizes = Regex::new(&rule).unwrap();
    let last = sizes.captures_iter(css).last();
    last.unwrap_or_else(|| panic!("no size of .{class} h1"))[1]
        .parse()
        .unwrap()
}

fn files(folder: &std::path::Path, extension: &str) -> Vec<std::path::PathBuf> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            found.extend(files(&path, extension));
        } else if path.extension().is_some_and(|e| e == extension) {
            found.push(path);
        }
    }
    found
}

fn titles(site: &std::path::Path) -> Vec<(&'static str, String)> {
    let mut titles = Vec::new();
    for page in files(&site.join("content"), "md") {
        let text = read(&page);
        let front = text.split("+++").nth(1).unwrap_or_default();
        let front: toml::Table = front
            .parse()
            .unwrap_or_else(|e| panic!("{}: {e}", page.display()));
        let heading = front.get("extra").and_then(|e| e.get("heading"));
        if let Some(title) = heading.or(front.get("title")).and_then(|t| t.as_str()) {
            titles.push(("post-title", title.to_owned()));
        }
    }
    let written = Regex::new(r#"(?s)title-page dl-title".*?<h1 id="title">([^<]+)</h1>"#).unwrap();
    for template in files(&site.join("templates"), "html") {
        if let Some(title) = written.captures(&read(&template)) {
            titles.push(("dl-title", title[1].to_owned()));
        }
    }
    titles
}

#[test]
fn each_word_of_a_title_fits_in_a_window_of_320_px() {
    let root = repo();
    let css = read(&root.join("site/static/css/site.css"));
    let ttf = std::fs::read(root.join("crates/ryn-ui/assets/fonts/Literata-Medium.ttf")).unwrap();
    let units = f64::from(FontRef::new(&ttf).unwrap().head().unwrap().units_per_em());
    let titles = titles(&root.join("site"));
    assert!(titles.iter().any(|(_, t)| t == "Acknowledgements"));
    assert!(titles.iter().any(|(class, _)| *class == "post-title"));
    let mut wide = Vec::new();
    for (class, title) in &titles {
        let size = smallest_size(&css, class);
        for word in title.split_inclusive([' ', '-']).map(str::trim) {
            let advance: i32 = positions(&ttf, word, "").iter().map(|p| p.0).sum();
            let em = f64::from(advance) / units + SPACING * word.chars().count() as f64;
            if em * size > ROOM {
                wide.push(format!("{word}: {:.0} px at {size} px", em * size));
            }
        }
    }
    assert!(
        wide.is_empty(),
        "wider than the {ROOM} px of a window of 320 px: {wide:?}"
    );
}
