//! The actions of the languages and the fonts of the scripts. Each function runs off the UI
//! thread; its reply goes to the apply method of [`super::LanguagesState`].

use ryn_api::{ApiResult, Backend, LanguageSetting, Script, ScriptFont, ScriptFontUse};

use super::ChooseRequest;

/// The setting of the language and the Readwyn font of each script.
pub fn load(backend: &dyn Backend) -> ApiResult<(LanguageSetting, Vec<ScriptFont>)> {
    Ok((backend.language_setting()?, backend.script_fonts()?))
}

/// Chooses the language for the next start, and starts the download of the font that it
/// needs.
pub fn choose(backend: &dyn Backend, request: &ChooseRequest) -> ApiResult<()> {
    backend.set_language(request.language.as_deref())?;
    if let Some(script) = request.download {
        backend.download_script_font(script)?;
    }
    Ok(())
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

/// The faces of the Readwyn font of `script`, for the text system.
pub fn faces(backend: &dyn Backend, script: Script) -> ApiResult<Vec<Vec<u8>>> {
    backend.script_font_faces(script)
}
