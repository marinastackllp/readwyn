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
fn a_cover_link_to_another_host_is_dropped() {
    for url in [
        "HTTP://192.168.1.1/apply.cgi?action=reboot",
        "https://127.0.0.1:8080/admin?x=1",
        "https://localhost/a.jpg",
        "https://books.google.com:8080/a.jpg",
        "https://user@books.google.com/a.jpg",
        "https://books.google.com.example.test/a.jpg",
        "https://googleusercontent.com/a.jpg",
        "https://evilgoogleusercontent.com/a.jpg",
        "ftp://books.google.com/a.jpg",
        "file:///etc/passwd",
        "books.google.com/a.jpg",
    ] {
        assert_eq!(clean_cover_url(url), None, "{url}");
    }
}

#[test]
fn sec_a_cover_link_to_a_file_of_a_user_or_another_path_is_dropped() {
    for url in [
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
