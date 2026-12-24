use super::*;

struct Site {
    dir: tempfile::TempDir,
}

struct Spec {
    path: &'static str,
    title: &'static str,
    ld: &'static str,
    body: &'static str,
}

const SPECS: &[Spec] = &[
    Spec {
        path: "/",
        title: "Readwyn: a library",
        ld: r#"[{"@type":"WebSite"},{"@type":"SoftwareApplication"}]"#,
        body: r#"<h1>Readwyn</h1><h2 id="overview">Overview</h2><a href="/blog/">Blog</a><a href="/blog/a-post/">A post</a><img src="/x.png" alt="A capture">"#,
    },
    Spec {
        path: "/download/",
        title: "Download Readwyn",
        ld: r#"[{"@type":"SoftwareApplication"},{"@type":"BreadcrumbList"}]"#,
        body: r#"<h1>Download</h1><h2 id="server">Server</h2><a href="https://readwyn.com/">Home</a>"#,
    },
    Spec {
        path: "/blog/",
        title: "The blog",
        ld: r#"{"@type":"BreadcrumbList"}"#,
        body: r#"<h1>Blog</h1><a href="/blog/a-post/">A post</a><a href="/blog/?tag=kobo">Kobo</a>"#,
    },
    Spec {
        path: "/blog/a-post/",
        title: "A post",
        ld: r#"[{"@type":"BlogPosting"},{"@type":"BreadcrumbList"}]"#,
        body: r##"<h1>A post</h1><h2 id="one">One</h2><h3>Two</h3><a href="/download/">Get it</a><a href="/#overview">Overview</a><a href="#one">One</a><a href="/download/#server">Server</a><a href="https://example.com/">Out</a>"##,
    },
];

fn html(path: &str, title: &str, desc: &str, ld: &str, body: &str) -> String {
    let url = format!("{BASE}{path}");
    format!(
        "<!doctype html><html><head><title>{title}</title>\
             <meta name=description content=\"{desc}\">\
             <link rel=canonical href={url}>\
             <meta property=og:title content=\"{title}\"><meta property=og:description content=\"{desc}\">\
             <meta property=og:type content=website><meta property=og:url content={url}>\
             <meta property=og:image content={BASE}/share/mac-library.jpg><meta property=og:image:alt content=\"The library\">\
             <meta name=twitter:card content=summary_large_image><meta name=twitter:image content={BASE}/share/mac-library.jpg>\
             <script type=application/ld+json>{ld}</script></head><body>{body}</body></html>"
    )
}

fn desc(title: &str) -> String {
    format!("{title}: a description of this page that is long enough for the check.")
}

impl Site {
    fn new() -> Site {
        let site = Site {
            dir: tempfile::tempdir().unwrap(),
        };
        for spec in SPECS {
            site.page(
                spec.path,
                &html(spec.path, spec.title, &desc(spec.title), spec.ld, spec.body),
            );
        }
        site.page(
            "/tags/",
            "<html><head><title>Tags</title><meta name=robots content=noindex></head><body></body></html>",
        );
        site.write(
            "404.html",
            "<html><head><meta name=robots content=\"noindex, follow\"></head></html>",
        );
        site.write("x.png", "");
        site.write("share/mac-library.jpg", "");
        let locs: String = SPECS
            .iter()
            .map(|s| format!("<url><loc>{BASE}{}</loc></url>", s.path))
            .collect();
        site.write(
            "sitemap.xml",
            &format!("<?xml version=\"1.0\"?><urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">{locs}</urlset>"),
        );
        site.write(
            "robots.txt",
            &format!("User-agent: *\nAllow: /\nSitemap: {BASE}/sitemap.xml\n"),
        );
        site.write(
            "blog/atom.xml",
            &format!("<feed xmlns=\"http://www.w3.org/2005/Atom\"><entry><link href=\"{BASE}/blog/a-post/\"/></entry></feed>"),
        );
        site.write("blog/latest.json", "{\"posts\":[]}");
        site
    }

    fn write(&self, rel: &str, text: &str) {
        let file = self.dir.path().join(rel);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    }

    fn page(&self, path: &str, text: &str) {
        self.write(&format!("{}index.html", path.trim_start_matches('/')), text);
    }

    fn edit(&self, rel: &str, from: &str, to: &str) {
        let file = self.dir.path().join(rel);
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(text.contains(from), "{rel} has no {from:?}");
        std::fs::write(file, text.replacen(from, to, 1)).unwrap();
    }

    fn problems(&self) -> Vec<String> {
        check_build(self.dir.path()).0
    }
}

#[test]
fn a_good_build_has_no_problems() {
    let site = Site::new();
    assert_eq!(site.problems(), Vec::<String>::new());
    assert_eq!(
        check_build(site.dir.path()).1,
        ["/", "/blog/", "/blog/a-post/", "/download/"]
    );
}

#[test]
fn titles_and_descriptions_are_checked() {
    let site = Site::new();
    site.edit(
        "blog/index.html",
        "<title>The blog</title>",
        "<title>Download Readwyn</title>",
    );
    site.edit(
        "download/index.html",
        "<title>Download Readwyn</title>",
        "<title> </title>",
    );
    site.edit("blog/a-post/index.html", "name=description content=\"A post: a description of this page that is long enough for the check.\"", "name=description content=\"Too short\"");
    site.edit("index.html", "<meta name=description content=\"Readwyn: a library: a description of this page that is long enough for the check.\">", "");
    assert_eq!(
        site.problems(),
        [
            "/blog/a-post/: description of 9 characters (50 to 200)",
            "/download/: no title",
            "/: no meta description",
        ]
    );
    let site = Site::new();
    site.edit(
        "download/index.html",
        "<title>Download Readwyn</title>",
        "<title>The blog</title>",
    );
    site.edit(
        "download/index.html",
        "Download Readwyn: a description",
        "The blog: a description",
    );
    assert_eq!(
        site.problems(),
        [
            "/download/: title also on /blog/",
            "/download/: description also on /blog/",
        ]
    );
}

#[test]
fn the_canonical_address_and_the_cards_are_checked() {
    let site = Site::new();
    site.edit(
        "blog/index.html",
        "rel=canonical href=https://readwyn.com/blog/",
        "rel=canonical href=https://readwyn.com/blog",
    );
    site.edit(
        "download/index.html",
        "<meta property=og:type content=website>",
        "",
    );
    site.edit(
        "download/index.html",
        "<link rel=canonical href=https://readwyn.com/download/>",
        "",
    );
    site.edit(
        "index.html",
        "<meta property=og:url content=https://readwyn.com/>",
        "<meta property=og:url content=https://readwyn.com/x/>",
    );
    site.edit(
        "blog/a-post/index.html",
        "og:image content=https://readwyn.com/share/mac-library.jpg",
        "og:image content=https://readwyn.com/share/none.jpg",
    );
    assert_eq!(
        site.problems(),
        [
            "/blog/a-post/: share image https://readwyn.com/share/none.jpg is missing",
            "/blog/: canonical 'https://readwyn.com/blog', not https://readwyn.com/blog/",
            "/download/: canonical None, not https://readwyn.com/download/",
            "/download/: no og:type",
            "/: og:url is not the canonical address",
        ]
    );
}

#[test]
fn structured_data_is_checked() {
    let site = Site::new();
    site.edit(
        "index.html",
        r#"{"@type":"SoftwareApplication"}"#,
        r#"{"@type":"Thing"}"#,
    );
    site.edit(
        "blog/a-post/index.html",
        r#"[{"@type":"BlogPosting"},"#,
        r#"[{"@type":"BlogPosting"}"#,
    );
    assert_eq!(
        site.problems(),
        [
            "/blog/a-post/: structured data does not parse: expected `,` or `]` at line 1 column 25",
            "/blog/a-post/: no BreadcrumbList structured data",
            "/blog/a-post/: no BlogPosting structured data",
            "/: no SoftwareApplication structured data",
        ]
    );
}

#[test]
fn headings_and_images_are_checked() {
    let site = Site::new();
    site.edit(
        "index.html",
        "<h2 id=\"overview\">Overview</h2>",
        "<h1 id=\"overview\">Overview</h1>",
    );
    site.edit(
        "blog/a-post/index.html",
        "<h2 id=\"one\">One</h2><h3>Two</h3>",
        "<h2 id=\"one\">One</h2><h4>Two</h4><h6>Six</h6>",
    );
    site.edit("index.html", "alt=\"A capture\"", "alt=\" \"");
    site.edit(
        "blog/index.html",
        "<h1>Blog</h1>",
        "<h1>Blog</h1><img src=/y.png>",
    );
    assert_eq!(
        site.problems(),
        [
            "/blog/a-post/: heading h4 after h2",
            "/blog/: image /y.png without alt text",
            "/: 2 h1 elements",
            "/: image /x.png without alt text",
        ]
    );
}

#[test]
fn links_are_checked() {
    let site = Site::new();
    site.edit(
        "blog/a-post/index.html",
        "<a href=\"/download/\">Get it</a>",
        "<a href=\"/downloads/\">Get it</a>",
    );
    site.edit(
        "blog/a-post/index.html",
        "<a href=\"/#overview\">",
        "<a href=\"/#nowhere\">",
    );
    site.edit(
        "blog/a-post/index.html",
        "<a href=\"#one\">",
        "<a href=\"#two\">",
    );
    site.edit(
        "blog/index.html",
        "<a href=\"/blog/?tag=kobo\">",
        "<a href=\"/tags/#kobo\">",
    );
    site.edit(
        "index.html",
        "<a href=\"/blog/\">Blog</a><a href=\"/blog/a-post/\">A post</a>",
        "",
    );
    assert_eq!(
        site.problems(),
        [
            "/blog/a-post/: broken link /downloads/",
            "/blog/a-post/: link /#nowhere: no id 'nowhere'",
            "/blog/a-post/: link #two: no id 'two'",
            "/blog/a-post/: no link to /download/",
            "/blog/: link /tags/#kobo: no id 'kobo'",
            "/: no link to the blog",
        ]
    );
}

#[test]
fn a_post_links_to_a_feature() {
    let site = Site::new();
    site.edit(
        "blog/a-post/index.html",
        "<a href=\"/#overview\">",
        "<a href=\"/#Overview\">",
    );
    assert_eq!(
        site.problems(),
        [
            "/blog/a-post/: link /#Overview: no id 'Overview'",
            "/blog/a-post/: no link to a feature",
        ]
    );
}

#[test]
fn a_feature_link_goes_to_the_features() {
    for href in [
        "/features/",
        "/features/#kobo",
        "/#overview",
        "/#3d-library",
    ] {
        assert!(is_feature_link(href), "{href}");
    }
    for href in [
        "/",
        "/#",
        "/#Overview",
        "/features/#",
        "/features",
        "/blog/#kobo",
    ] {
        assert!(!is_feature_link(href), "{href}");
    }
}

#[test]
fn the_files_beside_the_pages_are_checked() {
    let site = Site::new();
    site.edit(
        "sitemap.xml",
        "<url><loc>https://readwyn.com/blog/</loc></url>",
        "<url><loc>https://readwyn.com/tags/</loc></url>",
    );
    site.edit("robots.txt", "Sitemap:", "Site map:");
    site.edit("blog/atom.xml", "/blog/a-post/", "/blog/b-post/");
    site.edit("404.html", "noindex, follow", "follow");
    assert_eq!(
        site.problems(),
        [
            "sitemap.xml: /blog/ is missing",
            "sitemap.xml: /tags/ is not a public page",
            "robots.txt: does not allow crawling or name the sitemap",
            "blog/atom.xml: /blog/a-post/ is missing",
            "404.html: no noindex",
        ]
    );
}

fn serve(answers: &'static [(&'static str, &'static str)]) -> String {
    use std::io::{BufRead, BufReader, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let mut reader = BufReader::new(stream);
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            let path = line.split(' ').nth(1).unwrap_or("").to_string();
            loop {
                let mut header = String::new();
                if reader.read_line(&mut header).unwrap() <= 2 {
                    break;
                }
            }
            let answer = answers
                .iter()
                .find(|(p, _)| *p == path)
                .map_or("200 OK", |(_, a)| a);
            let response =
                format!("HTTP/1.1 {answer}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
            reader.get_mut().write_all(response.as_bytes()).unwrap();
        }
    });
    address
}

#[test]
fn the_live_site_is_checked() {
    let live = serve(&[
        ("/gone/", "500 Internal Server Error"),
        ("/", "301 Moved Permanently\r\nLocation: /"),
        (
            "/download/server",
            "302 Found\r\nLocation: /download/#server",
        ),
        (
            "/download/server/",
            "308 Permanent Redirect\r\nLocation: https://example.com/",
        ),
        ("/no-such-page-2/", "404 Not Found"),
    ]);
    let problems = check_live(&live, &["/".into(), "/gone/".into()]);
    let host = live.trim_start_matches("http://");
    assert_eq!(problems[0], "live /: status 301");
    assert_eq!(problems[1], "live /gone/: status 500");
    assert_eq!(problems.len(), 6, "{problems:#?}");
    assert!(problems[2].starts_with(&format!("live https://www.{host}/: ")));
    assert!(problems[3].starts_with(&format!("live http://www.{host}/download/: ")));
    assert_eq!(
        problems[4],
        format!(
            "live {live}/download/server: 302 to {live}/download/#server, not a permanent redirect to {live}/download/#server"
        )
    );
    assert_eq!(
        problems[5],
        format!(
            "live {live}/download/server/: 308 to https://example.com/, not a permanent redirect to {live}/download/#server"
        )
    );
    let live = serve(&[]);
    let problems = check_live(&live, &[]);
    assert_eq!(
        problems.last().unwrap(),
        "live unknown address: status 200, not 404"
    );
    assert!(problems[0].starts_with(&format!("live {live}/: 200 to None,")));
}

#[test]
fn an_internal_link_has_a_path_and_a_fragment() {
    let internal = |href: &str, path: &str, fragment: &str| {
        let found = target("/blog/a-post/", href);
        assert_eq!(found, Some((path.into(), fragment.into())), "{href}");
    };
    internal("https://readwyn.com", "/", "");
    internal("https://readwyn.com/a/#b", "/a/", "b");
    internal("/blog/?tag=kobo#x", "/blog/", "x");
    internal("#top", "/blog/a-post/", "top");
    internal("/größe/#größe", "/größe/", "größe");
    assert_eq!(target("/", "mailto:a@b.c"), None);
    assert_eq!(target("/", "https://example.com/"), None);
}

#[test]
fn a_relative_link_is_checked_from_the_path_of_its_page() {
    let post = |link: &str| {
        let site = Site::new();
        let spec = &SPECS[3];
        let body = format!("{}<a href=\"{link}\">Link</a>", spec.body);
        site.page(
            spec.path,
            &html(spec.path, spec.title, &desc(spec.title), spec.ld, &body),
        );
        site.problems()
    };
    for link in ["download/", "../a-post", "../../download/x/"] {
        assert_eq!(
            post(link),
            [format!("/blog/a-post/: broken link {link}")],
            "{link}"
        );
    }
    assert_eq!(
        post("../../download/#client"),
        ["/blog/a-post/: link ../../download/#client: no id 'client'"]
    );
    for link in [
        "../../download/#server",
        "../a-post/#one",
        "./",
        "?tag=kobo",
        "../../x.png",
        "mailto:a@b.c",
        "//example.com/download/",
    ] {
        assert_eq!(post(link), [""; 0], "{link}");
    }
}
