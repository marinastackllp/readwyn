use ryn_api::{DictionaryState, Library3dMaterials};

use super::*;

fn materials(kept: u64, download: DictionaryState) -> Library3dMaterials {
    Library3dMaterials {
        folder: "/m".to_owned(),
        missing: 0,
        kept,
        download,
        accepted: true,
        stopped: false,
    }
}

#[test]
fn the_row_shows_the_kept_bytes_the_progress_or_none() {
    assert_eq!(
        materials_line(&materials(84_000_000, DictionaryState::NotDownloaded)),
        MaterialsLine::Kept(ryn_api::system::words_of("84 MB on this Mac".to_owned()))
    );
    let not_accepted = Library3dMaterials {
        accepted: false,
        ..materials(0, DictionaryState::NotDownloaded)
    };
    assert_eq!(
        materials_line(&not_accepted),
        MaterialsLine::None("Not downloaded. The 3D library asks when you open it.".to_owned())
    );
    assert_eq!(
        materials_line(&materials(
            34_000_000,
            DictionaryState::Downloading {
                done: 34_000_000,
                total: Some(84_000_000),
                seconds_left: Some(70),
            }
        )),
        MaterialsLine::Progress(0.4, "34 of 84 MB · about 1 min left".to_owned())
    );
    let finishing = DictionaryState::Finishing {
        done: 42_000_000,
        total: 84_000_000,
    };
    assert_eq!(
        materials_line(&materials(84_000_000, finishing)),
        MaterialsLine::Progress(0.5, "Getting it ready · 50%".to_owned())
    );
    let failed = DictionaryState::Failed {
        message: "The disk is full.".to_owned(),
    };
    assert_eq!(
        materials_line(&materials(34_000_000, failed)),
        MaterialsLine::Error("The disk is full.".to_owned())
    );
}

#[test]
fn a_download_that_stopped_before_its_first_file_goes_on_without_a_question() {
    use crate::library3d::Library3dScreen;

    let stopped = Library3dMaterials {
        missing: 84_000_000,
        ..materials(0, DictionaryState::NotDownloaded)
    };
    let mut screen = Library3dScreen::new(LibraryId("home".into()), Level::Admin, 640);
    assert!(screen.apply_materials(&stopped).download);
    assert_eq!(
        materials_line(&stopped),
        MaterialsLine::Agreed(
            "Not downloaded. The 3D library downloads the materials when you open it.".to_owned()
        )
    );
}

#[test]
fn the_tab_polls_while_the_materials_download() {
    let mut state = SettingsState::default();
    assert_eq!(state.tick(Tab::Library3d), TickLoad::Nothing);
    state.apply_materials(materials(
        0,
        DictionaryState::Downloading {
            done: 1,
            total: Some(2),
            seconds_left: None,
        },
    ));
    assert_eq!(state.tick(Tab::Library3d), TickLoad::Materials);
}
