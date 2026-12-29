use ryn_protocol::wire::Reply;

use super::*;
use crate::conn::fake;

fn begin_connect_at(url: &'static str) -> ApiResult<AuthStart> {
    let pool = fake::serve(move |_, _| (Reply::Ok(serde_json::json!({ "url": url })), Vec::new()));
    let cache = tempfile::tempdir().unwrap();
    Wired::remote(pool, cache.path().to_owned()).begin_connect("goodreads")
}

#[test]
fn sec_another_server_cannot_choose_a_non_web_address_to_open() {
    for url in [
        "file:///System/Applications/Utilities/Terminal.app",
        "http://www.goodreads.com/oauth/authorize",
        "https://www.goodreads.com/a b",
        "",
    ] {
        assert_eq!(
            begin_connect_at(url).map(|start| start.url),
            Err(ApiError::invalid(text!("client-connect-page-not-web"))),
            "{url:?}"
        );
    }
    let page = "https://www.goodreads.com/oauth/authorize?oauth_token=t";
    assert_eq!(begin_connect_at(page).unwrap().url, page);
}
