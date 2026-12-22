use super::*;

const NAME: &str = "Open English WordNet";

fn wordnet(state: DictionaryState, kept: u64) -> [DictionaryInfo; 1] {
    [DictionaryInfo {
        name: NAME.into(),
        state,
        downloadable: true,
        download_size: Some(11_400_000),
        disk_size: Some(24_000_000),
        kept,
        installed_at: None,
        language: None,
        attribution: None,
    }]
}

fn failed(kept: u64) -> [DictionaryInfo; 1] {
    let message = "The download stopped: this computer could not reach the server.".into();
    wordnet(DictionaryState::Failed { message }, kept)
}

fn downloading(done: u64, total: Option<u64>) -> [DictionaryInfo; 1] {
    let state = DictionaryState::Downloading {
        done,
        total,
        seconds_left: None,
    };
    wordnet(state, done)
}

fn tried(kept: u64) -> Retry {
    let mut retry = Retry::default();
    retry.start(NAME, &failed(kept), Timestamp(10_000));
    retry
}

/// Without a network the new try fails at once: "Trying again…" still shows for a moment.
#[test]
fn a_try_that_fails_at_once_shows_for_a_moment() {
    let mut retry = tried(0);
    retry.follow(&failed(0), Timestamp(10_020));
    assert!(retry.goes_on() && retry.shows(&failed(0)[0]));
    retry.follow(&failed(0), Timestamp(10_999));
    assert!(retry.goes_on());
    retry.follow(&failed(0), Timestamp(11_000));
    assert!(!retry.goes_on(), "the reason shows again");
}

/// The try shows until a server answers, however long that takes, then the bar takes over.
#[test]
fn a_try_shows_until_a_server_answers() {
    let mut retry = tried(5_000);
    retry.follow(&downloading(5_000, None), Timestamp(60_000));
    assert!(retry.goes_on(), "no server answered yet");
    retry.follow(&downloading(5_000, Some(11_306_835)), Timestamp(60_500));
    assert!(!retry.goes_on());

    // A server that gives no length answers with its first bytes.
    let mut retry = tried(5_000);
    retry.follow(&downloading(6_000, None), Timestamp(10_500));
    assert!(!retry.goes_on());
}

/// "Stop", and a dictionary that got ready or went, end the try. Another dictionary does
/// not show it.
#[test]
fn a_try_ends_with_its_download() {
    let mut retry = tried(0);
    let mut other = failed(0);
    other[0].name = "Another dictionary".into();
    assert!(!retry.shows(&other[0]));
    retry.end();
    assert!(!retry.goes_on());

    for state in [DictionaryState::Ready, DictionaryState::NotDownloaded] {
        let mut retry = tried(0);
        retry.follow(&wordnet(state, 0), Timestamp(10_100));
        assert!(!retry.goes_on());
    }
    let mut retry = tried(0);
    retry.follow(&[], Timestamp(10_100));
    assert!(!retry.goes_on());
}
