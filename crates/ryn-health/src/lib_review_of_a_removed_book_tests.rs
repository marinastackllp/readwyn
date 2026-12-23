use ryn_api::Format;
use ryn_api::health::MatchStrength;
use ryn_host::TestHost;

use super::*;

/// "Add books" finds a match for the file once. The book of the match is gone when the run ends.
struct TestHealthHost {
    host: TestHost,
    health: KnownHealth,
    thumbs: KnownThumbs,
    runs: Mutex<Vec<Vec<(PathBuf, AddMode)>>>,
}

ryn_host::forward_host!(TestHealthHost, host);

const GONE: BookId = BookId(7);
const NEW: BookId = BookId(8);

impl HealthHost for TestHealthHost {
    fn known_health(&self) -> &KnownHealth {
        &self.health
    }

    fn known_thumbs(&self) -> &KnownThumbs {
        &self.thumbs
    }

    fn add_book_files(
        &self,
        _: &LibraryId,
        files: &[(PathBuf, AddMode)],
    ) -> ApiResult<(AddReport, Vec<(PathBuf, Review)>)> {
        let mut runs = self.runs.lock();
        runs.push(files.to_vec());
        let mut report = AddReport::default();
        if runs.len() > 1 {
            report.added.push(NEW);
            return Ok((report, Vec::new()));
        }
        let review = Review {
            book: GONE,
            strength: MatchStrength::SameEdition,
            title: "Dune".to_owned(),
            authors: vec!["Frank Herbert".to_owned()],
            format: Format::Epub,
        };
        Ok((report, vec![(files[0].0.clone(), review)]))
    }

    fn begin_find_covers(&self, _: &LibraryId, _: &[BookId]) -> ApiResult<Job> {
        unreachable!("the add starts no search")
    }

    fn begin_fetch_details(
        &self,
        _: &LibraryId,
        _: Vec<(BookId, Vec<DetailField>)>,
    ) -> ApiResult<Job> {
        unreachable!("the add starts no search")
    }

    fn book(&self, _: &LibraryId, _: BookId) -> ApiResult<BookDetail> {
        unreachable!("the add reads no detail")
    }

    fn forget_comics(&self, _: &LibraryId, _: &[String]) {}

    fn detect_voice(&self, _: &LibraryId, _: BookId) -> ApiResult<()> {
        Ok(())
    }
}

#[test]
fn a_file_whose_match_is_gone_at_the_end_of_the_run_is_checked_again() {
    let host = TestHealthHost {
        host: TestHost::new(),
        health: KnownHealth::default(),
        thumbs: KnownThumbs::default(),
        runs: Mutex::new(Vec::new()),
    };
    let library = host.host.add_library("main");
    let file = (PathBuf::from("dune.epub"), AddMode::Check);
    let report = (&host as &dyn HealthHost)
        .add_in_modes(&library, std::slice::from_ref(&file))
        .unwrap();
    assert_eq!(report.added, [NEW], "{report:?}");
    assert!(report.review.is_empty());
    assert_eq!(*host.runs.lock(), [vec![file.clone()], vec![file]]);
}
