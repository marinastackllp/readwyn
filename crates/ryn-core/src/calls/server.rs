use crate::*;

fn no_server<T>() -> ApiResult<T> {
    // Not UI text: an error for developers: the app does not make this call on the core.
    Err(ApiError::other("Readwyn server is not supported"))
}

impl Core {
    fn reset_folder_access(&self) -> ApiResult<()> {
        match &self.access {
            Some(access) => access.reset(self.services.clock.now()).map(|_| ()),
            None => Err(crate::config::reset_refused(
                &self.paths.app_support.join("access.json"),
            )),
        }
    }
}

impl ServerCalls for Core {
    fn connection(&self) -> ApiResult<ryn_api::Connection> {
        Ok(ryn_api::Connection::this_mac(text!("core-this-mac")))
    }

    fn server_status(&self) -> ApiResult<ryn_api::ServerStatus> {
        no_server()
    }

    fn set_server_enabled(&self, _on: bool) -> ApiResult<()> {
        no_server()
    }

    fn reset_damaged_file(&self, file: ryn_api::DamagedFile) -> ApiResult<()> {
        match file {
            ryn_api::DamagedFile::FolderAccess => self.reset_folder_access(),
            _ => no_server(),
        }
    }

    fn set_listen(&self, _address: ryn_api::ListenAddress, _port: u16) -> ApiResult<()> {
        no_server()
    }

    fn set_menu_bar_icon(&self, _on: bool) -> ApiResult<()> {
        no_server()
    }

    fn connected_macs(&self) -> ApiResult<ryn_api::ConnectedMacs> {
        Ok(ryn_api::ConnectedMacs::default())
    }

    fn new_pairing_code(&self, _level: ryn_api::Level) -> ApiResult<ryn_api::PairingCode> {
        no_server()
    }

    fn answer_request(
        &self,
        _id: &str,
        _at: ryn_api::Timestamp,
        _allow: bool,
        _level: ryn_api::Level,
    ) -> ApiResult<()> {
        no_server()
    }

    fn set_guest_sees(&self, _sees: ryn_api::GuestSees) -> ApiResult<()> {
        no_server()
    }

    fn set_mac_level(&self, _id: &str, _level: ryn_api::Level) -> ApiResult<()> {
        no_server()
    }

    fn remove_mac(&self, _id: &str) -> ApiResult<()> {
        no_server()
    }

    fn reader_apps(&self) -> ApiResult<ryn_api::ReaderApps> {
        Ok(ryn_api::ReaderApps::default())
    }

    fn set_reader_app_sharing(&self, _on: bool) -> ApiResult<()> {
        no_server()
    }

    fn set_reader_app_port(&self, _port: u16) -> ApiResult<()> {
        no_server()
    }

    fn set_reader_app_names(&self, _names: &[String]) -> ApiResult<()> {
        no_server()
    }

    fn add_reader_app(
        &self,
        _name: &str,
        _currently_reading: bool,
    ) -> ApiResult<ryn_api::NewReaderApp> {
        no_server()
    }

    fn set_reader_app_currently_reading(&self, _id: &str, _on: bool) -> ApiResult<()> {
        no_server()
    }

    fn remove_reader_app(&self, _id: &str) -> ApiResult<()> {
        no_server()
    }

    fn connect_to(&self, _address: &str) -> ApiResult<ryn_api::Connection> {
        no_server()
    }

    fn pair_with_code(&self, _code: &str) -> ApiResult<ryn_api::Connection> {
        no_server()
    }

    fn ask_to_pair(&self) -> ApiResult<ryn_api::Connection> {
        no_server()
    }

    fn use_this_mac(&self) -> ApiResult<ryn_api::Connection> {
        no_server()
    }

    fn forget_server(&self, _server_id: &str) -> ApiResult<ryn_api::Connection> {
        no_server()
    }

    fn check_connection(&self) -> ApiResult<ryn_api::Connection> {
        self.connection()
    }

    fn chosen_server(&self) -> Option<Arc<dyn ryn_api::server::ChosenServer>> {
        None
    }

    fn computer_of_calls(&self) -> Option<ryn_api::Computer> {
        None
    }

    fn ask_for_level(&self, _level: ryn_api::Level) -> ApiResult<ryn_api::Connection> {
        no_server()
    }

    fn answer_access_request(
        &self,
        _id: &str,
        _allow: bool,
        _level: ryn_api::Level,
        _at: ryn_api::Timestamp,
    ) -> ApiResult<()> {
        no_server()
    }

    fn pending_changes(&self) -> ApiResult<ryn_api::PendingChanges> {
        Ok(ryn_api::PendingChanges::default())
    }

    fn take_refused_books(&self) -> ApiResult<Vec<ryn_api::RefusedBook>> {
        Ok(Vec::new())
    }

    fn refused_notes(&self) -> ApiResult<Vec<ryn_api::RefusedNote>> {
        Ok(Vec::new())
    }

    fn end_refused_notes(&self, _ids: &[String]) -> ApiResult<()> {
        // Not UI text: an error for developers: the app does not make this call on the core.
        Err(ApiError::other("refused notes are not supported"))
    }
}
