use super::*;

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|a| a.to_string()).collect()
}

#[test]
fn the_app_opens_the_page_of_open_or_of_a_readwyn_link() {
    let cwd = Path::new("/home/me");
    let open = args(&["readwyn", "--open", "readwyn://server"]);
    assert_eq!(urls_to_open(&open, cwd), ["readwyn://server"]);
    let link = args(&["/usr/bin/readwyn", "readwyn://server/pair"]);
    assert_eq!(urls_to_open(&link, cwd), ["readwyn://server/pair"]);
    assert!(urls_to_open(&args(&["readwyn"]), cwd).is_empty());
}

#[test]
fn the_app_opens_each_file_of_its_arguments() {
    let cwd = Path::new("/home/me/Books");
    let files = args(&[
        "readwyn",
        "file:///tmp/a%20b.epub",
        "/tmp/c.mobi",
        "relative/d.pdf",
        "--open",
        "file:///tmp/e.cbz",
    ]);
    assert_eq!(
        urls_to_open(&files, cwd),
        [
            "file:///tmp/a%20b.epub",
            "file:///tmp/c.mobi",
            "file:///home/me/Books/relative/d.pdf",
            "file:///tmp/e.cbz",
        ]
    );
}
