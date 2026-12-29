use super::clean_cover_url;

#[test]
fn a_google_cover_link_becomes_https_without_the_page_curl() {
    assert_eq!(
        clean_cover_url("http://books.google.com/books/content?id=x&edge=curl&zoom=1"),
        Some("https://books.google.com/books/content?id=x&zoom=1".to_owned())
    );
    assert_eq!(
        clean_cover_url("HTTP://Books.Google.com/books/content?id=x"),
        Some("https://books.google.com/books/content?id=x".to_owned())
    );
    assert_eq!(
        clean_cover_url("https://books.googleusercontent.com/c/1"),
        Some("https://books.googleusercontent.com/c/1".to_owned())
    );
}

#[test]
fn sec_a_cover_link_to_another_host_or_another_path_is_dropped() {
    for url in [
        "HTTP://192.168.1.1/apply.cgi?action=reboot",
        "https://127.0.0.1:8080/books/content?id=x",
        "https://localhost/books/content?id=x",
        "https://books.google.com:8080/books/content?id=x",
        "https://user@books.google.com/books/content?id=x",
        "https://books.google.com.example.test/books/content?id=x",
        "https://evilbooks.google.com/books/content?id=x",
        "ftp://books.google.com/books/content?id=x",
        "file:///books/content?id=x",
        "books.google.com/books/content?id=x",
        "https://googleusercontent.com/c/1",
        "https://evilgoogleusercontent.com/c/1",
        "https://doc-0k-zoo-docs.googleusercontent.com/docs/securesc/zoo/cover.jpg",
        "https://lh3.googleusercontent.com/a.jpg",
        "http://books.google.com/books/content/../../accounts/Logout?continue=https://zoo.invalid/",
        "https://books.google.com/books/content/%2e%2e/x?id=1",
        "https://books.google.com/accounts/Logout?continue=https://zoo.invalid/",
        "https://books.google.com/books/content%2F..%2Fx?id=1",
        "https://books.googleusercontent.com/../a.jpg",
    ] {
        assert_eq!(clean_cover_url(url), None, "{url}");
    }
    assert_eq!(
        clean_cover_url("https://books.google.com/books/publisher/content?id=x&zoom=3"),
        Some("https://books.google.com/books/publisher/content?id=x&zoom=3".to_owned())
    );
}
