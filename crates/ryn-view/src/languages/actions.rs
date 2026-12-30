use ryn_api::{ApiResult, Backend, LanguageSetting, Script, ScriptFont, ScriptFontUse};

use super::ChooseRequest;

pub fn load(backend: &dyn Backend) -> ApiResult<(LanguageSetting, Vec<ScriptFont>)> {
    Ok((backend.language_setting()?, backend.script_fonts()?))
}

pub fn choose(backend: &dyn Backend, request: &ChooseRequest) -> ApiResult<()> {
    backend.set_language(request.language.as_deref())?;
    if let Some(script) = request.download {
        backend
            .download_script_font(script)
            .map_err(crate::failure::not_done(|reason| {
                ryn_text::text!("shared-download-not-started", reason = reason)
            }))?;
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

pub fn faces(backend: &dyn Backend, script: Script) -> ApiResult<Vec<Vec<u8>>> {
    backend.script_font_faces(script)
}
