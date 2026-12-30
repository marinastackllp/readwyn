use ryn_api::{ApiError, PartialBackend};

use super::*;
use crate::state::ViewState;

const UNREAD: &str = "The settings do not read.";

struct UnreadSettings;

impl PartialBackend for UnreadSettings {
    fn connection(&self) -> ApiResult<Connection> {
        Ok(Connection::this_mac("Mac"))
    }

    fn libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        Ok(vec![LibraryInfo {
            id: LibraryId("home".into()),
            name: "Home".into(),
            data_folder: "/l".into(),
        }])
    }

    fn services(&self) -> ApiResult<Vec<ServiceInfo>> {
        Ok(Vec::new())
    }

    fn device_options(&self) -> ApiResult<DeviceOptions> {
        Err(ApiError::new(ryn_api::ErrorKind::Other, UNREAD))
    }
}

#[test]
fn the_libraries_show_with_the_error_if_the_settings_do_not_read() {
    let own = DeviceOptions {
        convert_to_kepub: false,
        ..DeviceOptions::default()
    };
    let mut state = ViewState::default();
    state.sync.apply_options_of(None, own);

    let reply = reload_libraries(&UnreadSettings)
        .expect("the libraries read")
        .expect("the connection reads");
    let _ = state.apply_libraries(reply.libraries, reply.services, Some(reply.device_options));

    assert_eq!(state.library.current, Some(LibraryId("home".into())));
    let said = ryn_text::text!("sync-not-loaded", reason = UNREAD);
    assert_eq!(state.notices.message, Some(said));
    assert!(state.notices.is_error);
    assert_eq!(state.sync.shown_options(), Some(own));
}
