use ryn_api::{DictionaryState, Library3dMaterials};

use super::*;

fn materials(kept: u64, download: DictionaryState) -> Library3dMaterials {
    Library3dMaterials {
        folder: "/m".to_owned(),
        missing: 0,
        kept,
        download,
        accepted: true,
    }
}

#[test]
fn the_row_shows_the_kept_bytes_the_progress_or_none() {
    assert_eq!(
        materials_line(&materials(84_000_000, DictionaryState::NotDownloaded)),
        MaterialsLine::Kept(ryn_api::system::words_of("84 MB on this Mac".to_owned()))
    );
    assert_eq!(
        materials_line(&materials(0, DictionaryState::NotDownloaded)),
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

#[test]
fn remove_asks_first_and_calls_the_backend() {
    let mut state = SettingsState {
        confirm: Some(Confirm::RemoveMaterials { size: 84_000_000 }),
        ..SettingsState::default()
    };
    assert_eq!(
        state.begin_confirmed(),
        Some(ConfirmRun::Call(ConfirmCall::RemoveMaterials))
    );
    assert_eq!(
        Confirmed::MaterialsRemoved.reload(),
        Reload::only(SettingsList::Materials)
    );
}
