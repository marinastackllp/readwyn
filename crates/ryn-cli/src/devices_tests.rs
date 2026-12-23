use ryn_api::calls::PartialBackend;
use ryn_api::{ApiResult, LibraryId, LibraryInfo, ServiceInfo, SyncRecord, Timestamp};

use super::*;

#[test]
fn a_key_reads_from_two_lines_or_from_json() {
    let key = read_key("abc\n  xyz \n").unwrap();
    assert_eq!((key.key.as_str(), key.secret.as_str()), ("abc", "xyz"));
    let key = read_key(r#"{"key":"abc","secret":"xyz"}"#).unwrap();
    assert_eq!((key.key.as_str(), key.secret.as_str()), ("abc", "xyz"));
}

#[test]
fn a_key_without_its_secret_is_a_usage_error() {
    for text in ["abc", "", "a\nb\nc", r#"{"key":"abc"}"#, "{nothing"] {
        let error = read_key(text).unwrap_err();
        assert_eq!(crate::status_of(error.kind), 2, "{text}");
    }
}

/// One sync with Goodreads, then this number of syncs with an e-reader.
struct Syncs(usize);

impl PartialBackend for Syncs {
    fn libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        Ok(vec![LibraryInfo {
            id: LibraryId("library".into()),
            name: "Library".into(),
            data_folder: "library".into(),
        }])
    }

    fn services(&self) -> ApiResult<Vec<ServiceInfo>> {
        Ok(vec![ServiceInfo {
            id: "goodreads".into(),
            name: "Goodreads".into(),
            connected: true,
            last_synced: None,
            developer_key: Default::default(),
        }])
    }

    fn recent_syncs(&self, _: &LibraryId, limit: u32) -> ApiResult<Vec<SyncRecord>> {
        let mut peers = vec!["kobo:1"; self.0];
        peers.push("service:goodreads");
        Ok(peers
            .into_iter()
            .take(limit as usize)
            .map(|peer| SyncRecord {
                at: Timestamp(1_000),
                peer: peer.into(),
                name: peer.into(),
                direction: None,
                changes: 1,
                unticked: 0,
                left_out: 0,
            })
            .collect())
    }
}

#[test]
fn the_history_of_a_service_finds_its_syncs_behind_many_syncs_with_e_readers() {
    for e_reader_syncs in [0, 80, 1_000] {
        let args = ["service", "history", "goodreads"].map(str::to_owned);
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let backend = Syncs(e_reader_syncs);
        let code = crate::run(&backend, &crate::Env::default(), &args, &mut out, &mut err);
        assert_eq!(code, 0, "{}", String::from_utf8_lossy(&err));
        let history: Value = serde_json::from_slice(&out).unwrap();
        assert_eq!(history.as_array().unwrap().len(), 1, "{e_reader_syncs}");
        assert_eq!(history[0]["peer"], "service:goodreads");
    }
}
