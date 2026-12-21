//! The search basics of every public page of the website: `ryn-site seo DIR [--live URL]`.
//!
//! `tools/site seo` runs it on a fresh build (`docs/website/site.md`, "Search"). DIR is the built
//! site. A public page is each `index.html` of DIR without a robots "noindex". For each
//! public page the check requires:
//!
//! - a title and a meta description that no other page has, and a description of 50 to 200
//!   characters,
//! - a canonical link to its own address under `BASE`, and the Open Graph and Twitter card
//!   tags, with a share image that exists in DIR,
//! - structured data that parses: WebSite and SoftwareApplication on /, SoftwareApplication
//!   on /download/, BlogPosting on each post, and BreadcrumbList on each page but /,
//! - one h1, and no heading that skips a level,
//! - alt text on each image,
//! - internal links and fragments that exist,
//! - on a post: a link to /download/ and to a feature (`/features/`, a feature of it, or a part
//!   of the landing page).
//!
//! It also checks that the sitemap lists exactly the public pages, that `robots.txt` allows
//! crawling and names the sitemap, that the Atom feed of the blog lists each post, that `blog/latest.json`
//! parses, that the landing page links to the blog, and that `404.html` has "noindex".
//!
//! With `--live URL` it also fetches the live site: each address of the sitemap must answer
//! 200, http and www must redirect permanently to the canonical address, an unknown address
//! must answer 404, and /download/server must redirect permanently.
//!
//! It prints one line for each problem and fails if there is one.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::Duration;

// The check parses the built pages: `minify_html` of Zola removes the quotes of attribute
// values (`<script type=application/ld+json>`), so a search for quoted strings misses them.
use scraper::{ElementRef, Html};

use crate::text::quoted;

const BASE: &str = "https://readwyn.com";

#[derive(Default)]
struct Page {
    /// The text of the first `<title>` of the HTML namespace.
    title: String,
    /// The `content` of each `<meta>` by its `property` or `name`; the last one wins.
    meta: HashMap<String, String>,
    /// The `href` of each `<link>` by its `rel`; the first one wins.
    links: HashMap<String, String>,
    /// The text of each `<script type="application/ld+json">`.
    ld: Vec<String>,
    headings: Vec<u8>,
    /// The `src` and the `alt` of each image.
    images: Vec<(Option<String>, Option<String>)>,
    hrefs: Vec<String>,
    ids: HashSet<String>,
}

fn parse(html: &str) -> Page {
    let doc = Html::parse_document(html);
    let mut page = Page::default();
    let mut title = None;
    for node in doc.tree.root().descendants() {
        let Some(el) = ElementRef::wrap(node) else {
            continue;
        };
        let attr = |name: &str| el.value().attr(name);
        if let Some(id) = attr("id") {
            page.ids.insert(id.to_string());
        }
        let html_ns = &*el.value().name.ns == "http://www.w3.org/1999/xhtml";
        match el.value().name() {
            "title" if html_ns && title.is_none() => {
                title = Some(el.text().collect::<String>().trim().to_string());
            }
            "meta" => {
                let key = attr("property")
                    .filter(|k| !k.is_empty())
                    .or(attr("name"))
                    .filter(|k| !k.is_empty());
                if let Some(key) = key {
                    page.meta
                        .insert(key.to_string(), attr("content").unwrap_or("").to_string());
                }
            }
            "link" => {
                if let Some(rel) = attr("rel").filter(|r| !r.is_empty()) {
                    page.links
                        .entry(rel.to_string())
                        .or_insert_with(|| attr("href").unwrap_or("").to_string());
                }
            }
            "script" if attr("type") == Some("application/ld+json") => {
                page.ld.push(el.text().collect());
            }
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" if html_ns => {
                page.headings.push(el.value().name().as_bytes()[1] - b'0');
            }
            "img" => page.images.push((
                attr("src").map(str::to_string),
                attr("alt").map(str::to_string),
            )),
            "a" => {
                if let Some(href) = attr("href") {
                    page.hrefs.push(href.to_string());
                }
            }
            _ => {}
        }
    }
    page.title = title.unwrap_or_default();
    page
}

fn read(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

/// The `@type` of each item of the structured data of a page.
fn types(page: &Page) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for block in &page.ld {
        let data: serde_json::Value = serde_json::from_str(block).map_err(|e| e.to_string())?;
        let items = match data {
            serde_json::Value::Array(items) => items,
            item => vec![item],
        };
        for item in items {
            if let Some(kind) = item.get("@type").and_then(|t| t.as_str()) {
                out.push(kind.to_string());
            }
        }
    }
    Ok(out)
}

/// The path and the fragment of an internal link, or `None` for an external one.
fn target(href: &str) -> Option<(&str, &str)> {
    let href = match href.strip_prefix(BASE) {
        Some("") => "/",
        Some(rest) => rest,
        None => href,
    };
    if !href.starts_with('/') && !href.starts_with('#') {
        return None;
    }
    let (path, frag) = href.split_once('#').unwrap_or((href, ""));
    // A query only sets the filter of the blog index (/blog/?tag=kobo): the page is the same.
    let path = path.split_once('?').map_or(path, |(path, _)| path);
    Some((path, frag))
}

fn index_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            index_files(&path, out);
        } else if path.file_name().is_some_and(|n| n == "index.html") {
            out.push(path);
        }
    }
}

/// The address of the page of `file`, below `root`: `/` or `/a/b/`.
fn page_path(root: &Path, file: &Path) -> String {
    let rel = file
        .parent()
        .and_then(|dir| dir.strip_prefix(root).ok())
        .map(|rel| {
            rel.components()
                .map(|c| c.as_os_str().to_string_lossy().into_owned())
                .collect::<Vec<_>>()
                .join("/")
        })
        .unwrap_or_default();
    if rel.is_empty() {
        "/".to_string()
    } else {
        format!("/{rel}/")
    }
}

fn sitemap_paths(xml: &str) -> Result<BTreeSet<String>, String> {
    let doc = roxmltree::Document::parse(xml).map_err(|e| e.to_string())?;
    Ok(doc
        .descendants()
        .filter(|n| n.has_tag_name(("http://www.sitemaps.org/schemas/sitemap/0.9", "loc")))
        .map(|n| {
            let text = n.text().unwrap_or("");
            text.strip_prefix(BASE).unwrap_or(text).to_string()
        })
        .collect())
}

/// The URL path of the first link of each entry of an Atom feed.
fn feed_paths(xml: &str) -> Result<HashSet<String>, String> {
    const ATOM: &str = "http://www.w3.org/2005/Atom";
    let doc = roxmltree::Document::parse(xml).map_err(|e| e.to_string())?;
    Ok(doc
        .root_element()
        .children()
        .filter(|n| n.has_tag_name((ATOM, "entry")))
        .filter_map(|entry| entry.children().find(|n| n.has_tag_name((ATOM, "link"))))
        .map(|link| {
            let href = link.attribute("href").unwrap_or("");
            href.strip_prefix(BASE).unwrap_or(href).to_string()
        })
        .collect())
}

fn is_post(path: &str) -> bool {
    path.starts_with("/blog/") && path != "/blog/"
}

/// A link to the features: `/features/`, or `/features/#` or `/#` and a slug.
fn is_feature_link(href: &str) -> bool {
    href == "/features/"
        || href
            .strip_prefix("/features/#")
            .or_else(|| href.strip_prefix("/#"))
            .is_some_and(is_slug)
}

/// A slug: lowercase ASCII letters, digits, and hyphens, at least one.
fn is_slug(slug: &str) -> bool {
    !slug.is_empty()
        && slug
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// The problems of the build in `root`, and the paths of its sitemap.
fn check_build(root: &Path) -> (Vec<String>, Vec<String>) {
    let mut problems = Vec::new();
    let mut files = Vec::new();
    index_files(root, &mut files);
    files.sort();
    let mut pages: BTreeMap<String, Page> = BTreeMap::new();
    let mut order = Vec::new();
    for file in &files {
        let path = page_path(root, file);
        let page = match read(file) {
            Ok(html) => parse(&html),
            Err(error) => {
                problems.push(error);
                continue;
            }
        };
        if page
            .meta
            .get("robots")
            .is_some_and(|r| r.contains("noindex"))
        {
            continue;
        }
        order.push(path.clone());
        pages.insert(path, page);
    }

    let mut seen_titles: HashMap<&str, &str> = HashMap::new();
    let mut seen_desc: HashMap<&str, &str> = HashMap::new();
    for path in &order {
        let p = &pages[path];
        let mut bad = |msg: String| problems.push(format!("{path}: {msg}"));
        let url = format!("{BASE}{path}");
        if p.title.is_empty() {
            bad("no title".into());
        } else if let Some(other) = seen_titles.get(p.title.as_str()) {
            bad(format!("title also on {other}"));
        }
        seen_titles.entry(&p.title).or_insert(path);
        let desc = p.meta.get("description").map_or("", String::as_str);
        let length = desc.chars().count();
        if desc.is_empty() {
            bad("no meta description".into());
        } else if let Some(other) = seen_desc.get(desc) {
            bad(format!("description also on {other}"));
        } else if !(50..=200).contains(&length) {
            bad(format!("description of {length} characters (50 to 200)"));
        }
        seen_desc.entry(desc).or_insert(path);
        let canonical = p.links.get("canonical");
        if canonical != Some(&url) {
            let shown = canonical.map_or("None".to_string(), |c| quoted(c));
            bad(format!("canonical {shown}, not {url}"));
        }
        for key in [
            "og:title",
            "og:description",
            "og:type",
            "og:url",
            "og:image",
            "og:image:alt",
            "twitter:card",
            "twitter:image",
        ] {
            if p.meta.get(key).is_none_or(String::is_empty) {
                bad(format!("no {key}"));
            }
        }
        if p.meta.get("og:url") != Some(&url) {
            bad("og:url is not the canonical address".into());
        }
        let image = p.meta.get("og:image").map_or("", String::as_str);
        if let Some(rel) = image.strip_prefix(BASE)
            && !root.join(rel.strip_prefix('/').unwrap_or(rel)).is_file()
        {
            bad(format!("share image {image} is missing"));
        }
        let found = types(p).unwrap_or_else(|error| {
            bad(format!("structured data does not parse: {error}"));
            Vec::new()
        });
        let mut want = if path == "/" {
            vec!["WebSite", "SoftwareApplication"]
        } else {
            vec!["BreadcrumbList"]
        };
        if path == "/download/" {
            want.push("SoftwareApplication");
        }
        if is_post(path) {
            want.push("BlogPosting");
        }
        for kind in want {
            if !found.iter().any(|f| f == kind) {
                bad(format!("no {kind} structured data"));
            }
        }
        let h1 = p.headings.iter().filter(|&&h| h == 1).count();
        if h1 != 1 {
            bad(format!("{h1} h1 elements"));
        }
        if let Some(w) = p.headings.windows(2).find(|w| w[1] > w[0] + 1) {
            bad(format!("heading h{} after h{}", w[1], w[0]));
        }
        for (src, alt) in &p.images {
            if alt.as_deref().unwrap_or("").trim().is_empty() {
                bad(format!(
                    "image {} without alt text",
                    src.as_deref().unwrap_or("None")
                ));
            }
        }
        for href in &p.hrefs {
            let Some((tpath, frag)) = target(href) else {
                continue;
            };
            let tpath = if tpath.is_empty() {
                path.as_str()
            } else {
                tpath
            };
            let mut file = root.join(tpath.trim_start_matches('/'));
            if tpath.ends_with('/') {
                file = file.join("index.html");
            }
            if !file.is_file() {
                bad(format!("broken link {href}"));
                continue;
            }
            if !frag.is_empty() && file.file_name().is_some_and(|n| n == "index.html") {
                let has = match pages.get(tpath) {
                    Some(page) => page.ids.contains(frag),
                    None => read(&file).is_ok_and(|html| parse(&html).ids.contains(frag)),
                };
                if !has {
                    bad(format!("link {href}: no id {}", quoted(frag)));
                }
            }
        }
        if is_post(path) {
            if !p.hrefs.iter().any(|h| h == "/download/") {
                bad("no link to /download/".into());
            }
            if !p.hrefs.iter().any(|h| is_feature_link(h)) {
                bad("no link to a feature".into());
            }
        }
    }

    if let Some(landing) = pages.get("/")
        && !landing.hrefs.iter().any(|h| h.starts_with("/blog/"))
    {
        problems.push("/: no link to the blog".into());
    }

    let public: BTreeSet<String> = pages.keys().cloned().collect();
    let listed = match read(&root.join("sitemap.xml")).and_then(|xml| sitemap_paths(&xml)) {
        Ok(listed) => listed,
        Err(error) => {
            problems.push(format!("sitemap.xml: {error}"));
            BTreeSet::new()
        }
    };
    for path in public.difference(&listed) {
        problems.push(format!("sitemap.xml: {path} is missing"));
    }
    for path in listed.difference(&public) {
        problems.push(format!("sitemap.xml: {path} is not a public page"));
    }

    let robots = read(&root.join("robots.txt")).unwrap_or_default();
    if !robots.contains(&format!("Sitemap: {BASE}/sitemap.xml")) || !robots.contains("Allow: /") {
        problems.push("robots.txt: does not allow crawling or name the sitemap".into());
    }

    match read(&root.join("blog/atom.xml")).and_then(|xml| feed_paths(&xml)) {
        Ok(in_feed) => {
            for path in public.iter().filter(|p| is_post(p)) {
                if !in_feed.contains(path) {
                    problems.push(format!("blog/atom.xml: {path} is missing"));
                }
            }
        }
        Err(error) => problems.push(format!("blog/atom.xml: {error}")),
    }
    if let Err(error) = read(&root.join("blog/latest.json")).and_then(|json| {
        serde_json::from_str::<serde_json::Value>(&json).map_err(|e| e.to_string())
    }) {
        problems.push(format!("blog/latest.json: {error}"));
    }

    let not_found = read(&root.join("404.html")).map(|html| parse(&html));
    if !not_found.is_ok_and(|p| p.meta.get("robots").is_some_and(|r| r.contains("noindex"))) {
        problems.push("404.html: no noindex".into());
    }
    (problems, listed.into_iter().collect())
}

/// The status and the `Location` of a GET of `url`, without following a redirect.
fn fetch(agent: &ureq::Agent, url: &str) -> Result<(u16, Option<String>), String> {
    let response = agent.get(url).call().map_err(|e| e.to_string())?;
    let location = response
        .headers()
        .get("location")
        .and_then(|l| l.to_str().ok())
        .map(str::to_string);
    Ok((response.status().as_u16(), location))
}

fn check_live(live: &str, paths: &[String]) -> Vec<String> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .max_redirects(0)
        .http_status_as_error(false)
        .user_agent("site-seo")
        .timeout_global(Some(Duration::from_secs(30)))
        .build()
        .into();
    let mut problems = Vec::new();
    for path in paths {
        match fetch(&agent, &format!("{live}{path}")) {
            Ok((200, _)) => {}
            Ok((status, _)) => problems.push(format!("live {path}: status {status}")),
            Err(error) => problems.push(format!("live {path}: {error}")),
        }
    }
    let host = live.split_once("://").map_or(live, |(_, host)| host);
    let redirects = [
        (format!("http://{host}/"), format!("{live}/")),
        (format!("https://www.{host}/"), format!("{live}/")),
        (
            format!("http://www.{host}/download/"),
            format!("{live}/download/"),
        ),
        (
            format!("{live}/download/server"),
            format!("{live}/download/#server"),
        ),
        (
            format!("{live}/download/server/"),
            format!("{live}/download/#server"),
        ),
    ];
    for (url, want) in redirects {
        match fetch(&agent, &url) {
            Ok((status, location)) => {
                let location = location.map(|l| {
                    if l.starts_with("http") {
                        l
                    } else {
                        format!("{live}{l}")
                    }
                });
                if !matches!(status, 301 | 308) || location.as_deref() != Some(want.as_str()) {
                    problems.push(format!(
                        "live {url}: {status} to {}, not a permanent redirect to {want}",
                        location.as_deref().unwrap_or("None")
                    ));
                }
            }
            Err(error) => problems.push(format!("live {url}: {error}")),
        }
    }
    match fetch(&agent, &format!("{live}/no-such-page-{}/", paths.len())) {
        Ok((404, _)) => {}
        Ok((status, _)) => problems.push(format!("live unknown address: status {status}, not 404")),
        Err(error) => problems.push(format!("live unknown address: {error}")),
    }
    problems
}

pub fn run(root: &Path, live: Option<&str>) -> Result<bool, String> {
    if !root.is_dir() {
        return Err(format!("{}: no build", root.display()));
    }
    let (mut problems, paths) = check_build(root);
    if let Some(live) = live {
        problems.extend(check_live(live, &paths));
    }
    for problem in &problems {
        println!("{problem}");
    }
    println!("{} pages, {} problems", paths.len(), problems.len());
    Ok(problems.is_empty())
}

#[cfg(test)]
#[path = "seo_tests.rs"]
mod tests;
