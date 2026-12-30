use ryn_api::{ApiResult, Backend, LanguageSetting, Script, ScriptFont, ScriptFontUse};

use super::ChooseRequest;
use crate::failure::not_done;
use crate::reader::place::setting_not_saved;

pub fn load(backend: &dyn Backend) -> ApiResult<(LanguageSetting, Vec<ScriptFont>)> {
    Ok((backend.language_setting()?, backend.script_fonts()?))
}

/// The inner result is of the font: the language is stored also if the font does not come.
pub fn choose(backend: &dyn Backend, request: &ChooseRequest) -> ApiResult<ApiResult<()>> {
    backend
        .set_language(request.language.as_deref())
        .map_err(setting_not_saved)?;
    let Some(script) = request.download else {
        return Ok(Ok(()));
    };
    Ok(backend
        .download_script_font(script)
        .map_err(not_done(|reason| {
            ryn_text::text!("languages-font-not-downloaded", reason = reason)
        })))
}

pub fn download(backend: &dyn Backend, script: Script) -> ApiResult<()> {
    backend.download_script_font(script)
}

pub fn stop(backend: &dyn Backend, script: Script) -> ApiResult<()> {
    backend.stop_script_font_download(script)
}

pub fn remove(backend: &dyn Backend, script: Script) -> ApiResult<()> {
    backend.remove_script_font(script)
}

pub fn set_use(backend: &dyn Backend, script: Script, used: ScriptFontUse) -> ApiResult<()> {
    backend.set_script_font_use(script, used)
}

pub fn close_offer(backend: &dyn Backend, language: &str) -> ApiResult<()> {
    backend.close_language_offer(language)
}

pub fn faces(backend: &dyn Backend, script: Script) -> ApiResult<Vec<Vec<u8>>> {
    backend.script_font_faces(script)
}
