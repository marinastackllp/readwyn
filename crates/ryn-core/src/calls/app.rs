//! The area trait `AppCalls` of [`ryn_api::Backend`] for [`Core`].

use crate::*;

impl AppCalls for Core {
    fn sandboxed(&self) -> bool {
        self.access.is_some()
    }

    fn remember_folder(&self, folder: &std::path::Path, with: ryn_api::FolderUse) -> ApiResult<()> {
        match &self.access {
            Some(access) => access.remember(folder, with),
            None => Ok(()),
        }
    }

    fn reader_settings(&self) -> ApiResult<ReaderSettings> {
        Ok(config::Settings::read(&self.paths)?.reader)
    }

    fn set_reader_settings(&self, settings: ReaderSettings) -> ApiResult<()> {
        config::Settings::update_set(&self.paths, &["/reader".to_owned()], |stored| {
            stored.reader = settings;
            Ok(())
        })
    }

    fn reader_fonts(&self) -> ApiResult<Vec<ryn_api::AddedFont>> {
        reader_fonts::list(&self.paths)
    }

    fn add_reader_font(&self, file: &std::path::Path) -> ApiResult<ryn_api::AddedFont> {
        reader_fonts::add(&self.paths, file)
    }

    fn remove_reader_font(&self, id: u64) -> ApiResult<()> {
        reader_fonts::remove(&self.paths, id)
    }

    fn appearance(&self) -> ApiResult<ryn_api::Appearance> {
        Ok(config::Settings::read(&self.paths)?.appearance())
    }

    fn set_appearance(&self, appearance: ryn_api::Appearance) -> ApiResult<()> {
        config::Settings::update_set(&self.paths, &["/appearance".to_owned()], |stored| {
            stored.appearance = Some(appearance);
            Ok(())
        })
    }

    fn accent_icon(
        &self,
        accent: ryn_api::Accent,
        program: &std::path::Path,
    ) -> ApiResult<Option<std::path::PathBuf>> {
        accent_icons::accent_icon_helper(self, accent, program)
    }

    fn download_accent_icon(
        &self,
        accent: ryn_api::Accent,
        program: &std::path::Path,
    ) -> ApiResult<std::path::PathBuf> {
        accent_icons::download_accent_icon_helper(self, accent, program)
    }

    fn update_notices(&self) -> ApiResult<Vec<ryn_api::UpdateNotice>> {
        Ok(self.update_notices_with(None))
    }

    fn dismiss_update(&self, kind: ryn_api::UpdateKind, version: &str) -> ApiResult<()> {
        updates::dismiss(&self.paths, kind, version)
    }

    fn crash_report(&self) -> ApiResult<Option<ryn_api::CrashReport>> {
        crash::pending(&self.paths)
    }

    fn dismiss_crash_report(&self, report: &ryn_api::CrashReport) -> ApiResult<()> {
        crash::dismiss(&self.paths, report)
    }

    fn command_line(&self) -> ApiResult<Option<ryn_api::CommandLine>> {
        command_line::status(self.access.is_some())
    }

    fn install_command_line(&self) -> ApiResult<ryn_api::CommandLine> {
        command_line::install(self.access.is_some())
    }

    fn command_line_folders(&self) -> ApiResult<Vec<std::path::PathBuf>> {
        match &self.access {
            Some(access) => access.allowed(),
            None => Ok(Vec::new()),
        }
    }

    fn allow_command_line_folder(
        &self,
        folder: &std::path::Path,
    ) -> ApiResult<Vec<std::path::PathBuf>> {
        match &self.access {
            Some(access) => {
                access.allow(folder)?;
                access.allowed()
            }
            None => Ok(Vec::new()),
        }
    }

    fn remove_command_line_folder(
        &self,
        folder: &std::path::Path,
    ) -> ApiResult<Vec<std::path::PathBuf>> {
        match &self.access {
            Some(access) => {
                access.disallow(folder)?;
                access.allowed()
            }
            None => Ok(Vec::new()),
        }
    }

    fn language_setting(&self) -> ApiResult<ryn_api::LanguageSetting> {
        Ok(languages::setting(&self.paths))
    }

    fn set_language(&self, language: Option<&str>) -> ApiResult<()> {
        languages::set(&self.paths, language)
    }

    fn close_language_offer(&self, language: &str) -> ApiResult<()> {
        languages::close_offer(&self.paths, language)
    }

    fn script_fonts(&self) -> ApiResult<Vec<ryn_api::ScriptFont>> {
        Ok(self
            .assets_fields
            .script_fonts
            .state(&self.paths, script_fonts::table()))
    }

    fn download_script_font(&self, script: ryn_api::Script) -> ApiResult<()> {
        self.assets_fields.script_fonts.start(
            &self.paths,
            script_fonts::table(),
            self.services.http.clone(),
            script,
        )
    }

    fn stop_script_font_download(&self, script: ryn_api::Script) -> ApiResult<()> {
        self.assets_fields.script_fonts.stop(script);
        Ok(())
    }

    fn remove_script_font(&self, script: ryn_api::Script) -> ApiResult<()> {
        self.assets_fields.script_fonts.remove(&self.paths, script)
    }

    fn set_script_font_use(
        &self,
        script: ryn_api::Script,
        used: ryn_api::ScriptFontUse,
    ) -> ApiResult<()> {
        script_fonts::choose(&self.paths, script, used)
    }

    fn script_font_faces(&self, script: ryn_api::Script) -> ApiResult<Vec<Vec<u8>>> {
        Ok(script_fonts::faces_in(
            &self.paths,
            script_fonts::table(),
            script,
        ))
    }
}
