use super::*;

fn allowed(request: &Request, hop: u32, url: &str) -> bool {
    redirect_allowed(request, hop, url).is_ok()
}

#[test]
fn sec_a_redirect_into_the_local_network_is_refused_in_each_form_of_the_address() {
    let request = Request::get("https://books.google.com/books/content?id=x");
    for url in [
        "https://192.168.1.1/cgi-bin/luci/admin/system/reboot",
        "https://10.0.0.1/",
        "https://172.16.0.1/",
        "https://127.0.0.1/",
        "https://169.254.169.254/latest/meta-data/",
        "https://0.0.0.0/",
        "https://100.64.0.1/",
        "https://2130706433/epping_forest_02.jpg",
        "https://127.1/",
        "https://0x7f.0.0.1/",
        "https://0177.0.0.1/",
        "https://[::1]/",
        "https://[::]/",
        "https://[::ffff:127.0.0.1]/model_quantized.onnx",
        "https://[::ffff:7f00:1]/",
        "https://[::ffff:192.168.0.1]/",
        "https://[64:ff9b::c0a8:1]/",
        "https://[2002:c0a8:1::1]/",
        "https://[fd00::1]:8443/Assets.car",
        "https://[fe80::1]/",
        "https://[fec0::1]/",
        "https://[ff02::1]/",
        "https://[2001:db8::1]/",
        "https://[::7f00:1]/",
        "https://0.1.2.3/",
        "https://100.127.255.255/",
        "https://172.31.255.255/",
        "https://192.0.0.1/",
        "https://192.0.2.1/",
        "https://198.18.0.1/",
        "https://198.19.255.255/",
        "https://224.0.0.1/",
        "https://240.0.0.1/",
        "https://255.255.255.255/",
        "https://localhost/",
        "https://LOCALHOST./",
        "https://router.localhost/",
        "https://printer.local/",
        "https://nas.home.arpa/",
    ] {
        assert!(!allowed(&request, 1, url), "{url}");
    }
}

#[test]
fn sec_a_redirect_to_plain_http_is_refused() {
    let request = Request::get("https://en-word.net/downloads/x.xml.gz");
    assert!(!allowed(
        &request,
        1,
        "http://en-word.net/downloads/x.xml.gz"
    ));
    assert!(!allowed(
        &request,
        0,
        "http://en-word.net/downloads/x.xml.gz"
    ));
    assert!(!allowed(&request, 1, "file:///etc/passwd"));
}

#[test]
fn a_redirect_to_a_public_host_is_followed_up_to_the_limit() {
    let request = Request::get("https://openlibrary.org/isbn/9780306406157.json");
    assert!(allowed(
        &request,
        1,
        "https://openlibrary.org/books/OL1M.json"
    ));
    for host in [
        "93.184.216.34",
        "100.63.255.255",
        "100.128.0.1",
        "172.15.0.1",
        "172.32.0.1",
        "192.0.1.1",
        "192.1.0.1",
        "198.17.0.1",
        "198.20.0.1",
        "223.255.255.255",
        "[2606:2800:220:1::1]",
        "[2001:db9::1]",
        "[64:ff9b::5db8:d822]",
        "[2002:5db8:d822::1]",
        "[::ffff:93.184.216.34]",
    ] {
        let url = format!("https://{host}/a");
        assert!(allowed(&request, 1, &url), "{url}");
    }
    assert!(allowed(&request, MAX_REDIRECTS, "https://example.org/"));
    assert!(!allowed(
        &request,
        MAX_REDIRECTS + 1,
        "https://example.org/"
    ));
}

#[test]
fn the_request_itself_may_go_to_the_local_network() {
    let request = Request::get("https://127.0.0.1:8443/");
    assert!(allowed(&request, 0, &request.url));
}

#[test]
fn sec_a_pinned_request_stays_on_its_hosts() {
    let request = Request::get(
        "https://huggingface.co/onnx-community/Kokoro-82M-v1.0-ONNX/resolve/x/onnx/model.onnx",
    )
    .redirects_within(&[".hf.co", ".huggingface.co"]);
    assert!(allowed(
        &request,
        1,
        "https://huggingface.co/api/resolve-cache/x"
    ));
    assert!(allowed(&request, 1, "https://cas-bridge.xethub.hf.co/x"));
    assert!(allowed(
        &request,
        1,
        "https://cdn-lfs-us-1.huggingface.co/x"
    ));
    for url in [
        "https://cdn.zoo.invalid/model_quantized.onnx",
        "https://hf.co.zoo.invalid/x",
        "https://evilhf.co/x",
        "https://hf.co/x",
    ] {
        assert!(!allowed(&request, 1, url), "{url}");
    }
    let own_host_only = Request::get("https://downloads.readwyn.com/icons/x").redirects_within(&[]);
    assert!(allowed(
        &own_host_only,
        1,
        "https://downloads.readwyn.com/icons/y"
    ));
    assert!(!allowed(
        &own_host_only,
        1,
        "https://cdn.zoo.invalid/Assets.car"
    ));
}

#[test]
fn a_location_reads_against_the_address_of_the_answer() {
    let target = |location: &str| redirect_target("https://a.example/b/c?d=1", location).ok();
    assert_eq!(target("/x").as_deref(), Some("https://a.example/x"));
    assert_eq!(target("y").as_deref(), Some("https://a.example/b/y"));
    assert_eq!(target("../../../z").as_deref(), Some("https://a.example/z"));
    assert_eq!(
        target("//other.example/p").as_deref(),
        Some("https://other.example/p")
    );
    assert_eq!(
        target("https://2130706433/p").as_deref(),
        Some("https://127.0.0.1/p")
    );
}

#[test]
fn sec_a_request_without_redirects_follows_none_also_on_its_host() {
    let request = Request::get("https://www.goodreads.com/review/list/42.xml").no_redirects();
    assert!(allowed(&request, 0, &request.url));
    assert!(!allowed(
        &request,
        1,
        "https://www.goodreads.com/oauth/access_token?x="
    ));
}
