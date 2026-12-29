use ryn_api::{DictionaryState, Level, Library3dMaterials, LibraryId};

use super::*;
use crate::library3d::Library3dScreen;

fn screen() -> Library3dScreen {
    Library3dScreen::new(LibraryId("l".to_owned()), Level::Admin, 640)
}

fn materials(missing: u64, accepted: bool, download: DictionaryState) -> Library3dMaterials {
    Library3dMaterials {
        folder: "/m".to_owned(),
        missing,
        kept: 0,
        download,
        accepted,
        stopped: false,
    }
}

#[test]
fn a_tier_with_every_file_uses_the_folder() {
    let m = materials(0, true, DictionaryState::NotDownloaded);
    assert_eq!(scene_folder(&m), Some("/m".to_owned()));
    let without_a_folder = Library3dMaterials::default();
    assert_eq!(scene_folder(&without_a_folder), None);
    let mut s = screen();
    let step = s.apply_materials(&m);
    assert_eq!(s.materials, MaterialsView::Ready);
    assert_eq!(step, MaterialsStep::default());
}

#[test]
fn the_first_time_the_app_asks_and_not_now_keeps_plain_materials() {
    let m = materials(84_000_000, false, DictionaryState::NotDownloaded);
    assert_eq!(scene_folder(&m), None);
    let mut s = screen();
    let step = s.apply_materials(&m);
    assert_eq!(s.materials, MaterialsView::Ask { bytes: 84_000_000 });
    assert!(!step.download && !step.poll);
    s.decline_materials();
    assert_eq!(s.materials, MaterialsView::Declined);
    assert_eq!(s.apply_materials(&m), MaterialsStep::default());
    assert_eq!(s.materials, MaterialsView::Declined);
}

#[test]
fn yes_downloads_and_the_end_builds_the_scene_again() {
    let mut s = screen();
    s.apply_materials(&materials(
        84_000_000,
        false,
        DictionaryState::NotDownloaded,
    ));
    assert_eq!(
        s.accept_materials(),
        MaterialsStep {
            download: true,
            poll: true,
            ..MaterialsStep::default()
        }
    );
    let (share, line) = progress_line(&s.materials).unwrap();
    assert_eq!(share, 0.0);
    assert!(line.ends_with(" of 84 MB"), "{line}");
    let going = DictionaryState::Downloading {
        done: 34_000_000,
        total: Some(84_000_000),
        seconds_left: Some(70),
    };
    let step = s.apply_materials(&materials(50_000_000, true, going));
    assert!(step.poll && !step.rebuild);
    assert_eq!(
        progress_line(&s.materials),
        Some((
            0.4,
            "Downloading the materials · 34 of 84 MB · about 1 min left".to_owned()
        ))
    );
    let step = s.apply_materials(&materials(0, true, DictionaryState::NotDownloaded));
    assert!(step.rebuild && !step.poll);
    assert_eq!(s.materials, MaterialsView::Ready);
}

#[test]
fn after_a_yes_a_larger_library_downloads_without_a_question() {
    let mut s = screen();
    let step = s.apply_materials(&materials(30_000_000, true, DictionaryState::NotDownloaded));
    assert!(step.download && step.poll);
    assert!(matches!(s.materials, MaterialsView::Downloading { .. }));
    assert!(s.settings.materials, "a save of the settings keeps the yes");
}

#[test]
fn a_failure_shows_its_reason_and_stop_goes_back_to_plain() {
    let mut s = screen();
    let failed = DictionaryState::Failed {
        message: "The download stopped: the connection was lost.".to_owned(),
    };
    let step = s.apply_materials(&materials(30_000_000, true, failed));
    assert!(!step.poll && !step.download);
    assert_eq!(
        progress_line(&s.materials).map(|p| p.1),
        Some("The download stopped: the connection was lost.".to_owned())
    );
    s.stop_materials();
    assert_eq!(s.materials, MaterialsView::Declined);
}

#[test]
fn the_failed_download_of_another_tier_does_not_show_if_no_file_is_missing() {
    let mut s = screen();
    let failed = DictionaryState::Failed {
        message: "The download stopped: the connection was lost.".to_owned(),
    };
    let step = s.apply_materials(&materials(0, true, failed));
    assert_eq!(s.materials, MaterialsView::Ready);
    assert_eq!(progress_line(&s.materials), None);
    assert_eq!(step, MaterialsStep::default());
}

#[test]
fn the_question_names_the_tier_and_the_size() {
    assert_eq!(
        ask_text(ryn_library3d::Tier::Home, 84_000_000),
        (
            "Home library · 84 MB".to_owned(),
            "Download the wood, the plaster, and the furniture of your library? Until then, it shows plain surfaces.".to_owned()
        )
    );
}

fn going() -> DictionaryState {
    DictionaryState::Downloading {
        done: 34_000_000,
        total: Some(84_000_000),
        seconds_left: None,
    }
}

#[test]
fn a_stop_in_settings_ends_the_download_of_the_open_visit() {
    let mut s = screen();
    s.apply_materials(&materials(
        84_000_000,
        false,
        DictionaryState::NotDownloaded,
    ));
    s.accept_materials();
    s.apply_materials(&materials(50_000_000, true, going()));
    let stopped = Library3dMaterials {
        stopped: true,
        ..materials(50_000_000, true, DictionaryState::NotDownloaded)
    };
    assert_eq!(s.apply_materials(&stopped), MaterialsStep::default());
    assert_eq!(s.materials, MaterialsView::Declined);

    let mut next_visit = screen();
    assert!(next_visit.apply_materials(&stopped).download);
}

#[test]
fn the_end_of_a_download_for_a_smaller_library_starts_the_rest() {
    let mut s = screen();
    assert!(
        !s.apply_materials(&materials(50_000_000, true, going()))
            .download
    );
    let step = s.apply_materials(&materials(30_000_000, true, DictionaryState::NotDownloaded));
    assert!(step.download && step.poll);
}
