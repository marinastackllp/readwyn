//! The language of the app on this computer (`docs/ui/text.md`, "The language of the app"):
//! the choice of Settings › Language, and the preferred languages of the system.
//!
//! On macOS the choice is also the language of the app in the settings of the system
//! (System Settings › General › Language & Region › Applications): the key `AppleLanguages`
//! of the domain of the app. A change there wins over `settings.json` at the next start.

use ryn_api::{ApiResult, LanguageSetting};

use ryn_host::config::{self, Paths};

/// The preferred languages of the system, the first first. On macOS, the list
/// `AppleLanguages` of the global domain, without the language of the app; on Windows, the
/// languages of the user (`GetUserPreferredUILanguages`); on Linux, `LANGUAGE`, then
/// `LC_ALL`, `LC_MESSAGES`, and `LANG` ([`languages_of_environment`]).
pub(crate) fn system_languages() -> Vec<String> {
    platform::system_languages()
}

/// The language that the user chose: a folder of `locales/`, or `None` for the language of
/// the system. The choice is `language` of `settings.json`. On macOS it is also
/// `AppleLanguages` of the domain of the app, which System Settings › General › Language &
/// Region › Applications writes. If that key exists, it wins: a change in System Settings
/// shows in Settings at the next start.
pub(crate) fn chosen(paths: &Paths) -> Option<String> {
    let stored = config::Settings::load(paths).language;
    #[cfg(target_os = "macos")]
    if let Some(of_app) = platform::app_languages() {
        let available = ryn_text::languages();
        let refs: Vec<&str> = of_app.iter().map(String::as_str).collect();
        return ryn_text::language_of_system(&refs, &available).map(str::to_owned);
    }
    stored
}

/// The language setting of Settings › Language.
pub fn setting(paths: &Paths) -> LanguageSetting {
    LanguageSetting {
        chosen: chosen(paths),
        system: system_languages(),
        offers_closed: config::Settings::load(paths).language_offers_closed,
    }
}

/// Chooses the language of the app for its next start. `None`: the language of the
/// system.
pub fn set(paths: &Paths, language: Option<&str>) -> ApiResult<()> {
    let language = language.map(str::to_owned);
    config::Settings::update(paths, |stored| {
        stored.language = language.clone();
        Ok(())
    })?;
    #[cfg(target_os = "macos")]
    platform::set_app_language(language.as_deref());
    Ok(())
}

/// "Not now" on the offer of `language` in the library.
pub fn close_offer(paths: &Paths, language: &str) -> ApiResult<()> {
    config::Settings::update(paths, |stored| {
        if !stored.language_offers_closed.iter().any(|l| l == language) {
            stored.language_offers_closed.push(language.to_owned());
        }
        Ok(())
    })
}

/// The language of the app for this process: [`ryn_text::decide`] with the choice, the
/// system, and `drawable`, which tells if a script of a language has a font. Each process
/// calls it at its start, before its first text, and gives the decision to
/// [`ryn_text::set_language`].
pub fn decide(paths: &Paths, drawable: impl Fn(&str) -> bool) -> ryn_text::Decision {
    let variable = ryn_knobs::LANGUAGE.var();
    let chosen = chosen(paths);
    let system = system_languages();
    let system: Vec<&str> = system.iter().map(String::as_str).collect();
    ryn_text::decide(
        variable.as_deref(),
        chosen.as_deref(),
        &system,
        &ryn_text::languages(),
        drawable,
    )
}

/// Tells the system the language of this process, so that the parts that the system draws
/// (the open and save dialogs) use it. On Windows, the preferred UI languages of the
/// process (`SetProcessPreferredUILanguages`, with the full names of [`ui_languages`]): the
/// dialogs follow the language of the app if Windows has the language pack of that language.
/// On macOS, the key `AppleLanguages` of the domain of the app already does it ([`set`]). On
/// Linux, the dialogs belong to other processes.
pub fn use_in_process(language: &str) {
    #[cfg(windows)]
    platform::use_in_process(language);
    #[cfg(not(windows))]
    let _ = language;
}

/// The preferred UI languages of the process on Windows for the language `app` of the app (a folder
/// of `locales/`). Windows uses a language only by its full name: `de-DE` gives a German dialog,
/// and `de` gives an English one. The list gives the languages of the user (`preferred`), then the
/// UI languages of Windows on this computer (`installed`), that match `app`, then `app` itself.
/// Windows ignores a name that it does not have, and takes at most five.
pub fn ui_languages(app: &str, preferred: &[String], installed: &[String]) -> Vec<String> {
    let mut list: Vec<String> = Vec::new();
    for name in preferred.iter().chain(installed) {
        if matches_app_language(app, name) && !list.iter().any(|l| l.eq_ignore_ascii_case(name)) {
            list.push(name.clone());
        }
    }
    if !list.iter().any(|l| l.eq_ignore_ascii_case(app)) {
        list.push(app.to_owned());
    }
    if list.len() > 5 {
        // The name of the app stays last: it matches if Windows has it as it is.
        list.truncate(4);
        list.push(app.to_owned());
    }
    list
}

/// True if the Windows language `name` (for example `zh-TW`) is the language `app` of
/// the app (for example `zh-Hant`). Chinese matches by its script: `zh-Hans` takes `zh-CN`
/// and `zh-SG`, and `zh-Hant` takes `zh-TW`, `zh-HK`, and `zh-MO`.
fn matches_app_language(app: &str, name: &str) -> bool {
    if app.eq_ignore_ascii_case(name) {
        return true;
    }
    let (app_main, app_rest) = app.split_once('-').unwrap_or((app, ""));
    let (main, rest) = name.split_once('-').unwrap_or((name, ""));
    if !app_main.eq_ignore_ascii_case(main) {
        return false;
    }
    let rest = rest.to_ascii_lowercase();
    // Not UI text: the scripts and the regions of Chinese.
    match app_rest.to_ascii_lowercase().as_str() {
        "" => true,
        "hans" => rest.contains("hans") || ["cn", "sg"].contains(&rest.as_str()),
        "hant" => rest.contains("hant") || ["tw", "hk", "mo"].contains(&rest.as_str()),
        _ => false,
    }
}

/// The preferred languages in the environment of Linux: `LANGUAGE` (a list with `:`) if
/// a locale is set, then the first of `LC_ALL`, `LC_MESSAGES`, and `LANG` that is set.
/// The locale `C` and `POSIX` give no language.
pub fn languages_of_environment(get: impl Fn(&str) -> Option<String>) -> Vec<String> {
    let set = |name: &str| get(name).filter(|v| !v.is_empty());
    // Not UI text: the names of the variables of the locale.
    let locale = ["LC_ALL", "LC_MESSAGES", "LANG"]
        .into_iter()
        .find_map(set)
        .filter(|l| l != "C" && l != "POSIX" && !l.starts_with("C."));
    let mut languages = Vec::new();
    // `LANGUAGE` counts only with a locale, as gettext reads it.
    if locale.is_some()
        && let Some(list) = set("LANGUAGE")
    {
        languages.extend(list.split(':').filter(|l| !l.is_empty()).map(str::to_owned));
    }
    languages.extend(locale);
    languages
}

#[cfg(all(unix, not(target_os = "macos")))]
mod platform {
    pub fn system_languages() -> Vec<String> {
        super::languages_of_environment(|name| std::env::var(name).ok())
    }
}

#[cfg(windows)]
mod platform {
    use windows::Win32::Globalization::{
        EnumUILanguagesW, GetUserPreferredUILanguages, MUI_LANGUAGE_NAME,
        SetProcessPreferredUILanguages,
    };
    use windows::core::{BOOL, PCWSTR, PWSTR};

    pub fn use_in_process(language: &str) {
        let names = super::ui_languages(language, &system_languages(), &installed());
        // A list of names, each ended by a 0, and the list ended by a second 0.
        let mut list: Vec<u16> = Vec::new();
        for name in &names {
            list.extend(name.encode_utf16());
            list.push(0);
        }
        list.push(0);
        let mut count = 0u32;
        // SAFETY: the list is a list of names, ended by two zeros, as the call expects. A
        // language without its language pack on this computer is ignored by the system.
        let _ = unsafe {
            SetProcessPreferredUILanguages(
                MUI_LANGUAGE_NAME,
                PCWSTR(list.as_ptr()),
                Some(&mut count),
            )
        };
    }

    /// The UI languages of Windows on this computer: the languages of its language packs.
    fn installed() -> Vec<String> {
        unsafe extern "system" fn add(name: PCWSTR, list: isize) -> BOOL {
            // SAFETY: `list` is the `Vec` of `installed`, alive for the whole enumeration,
            // and `name` is a name ended by a 0, as the enumeration gives it.
            unsafe {
                let list = &mut *(list as *mut Vec<String>);
                if let Ok(name) = name.to_string() {
                    list.push(name);
                }
            }
            BOOL(1)
        }
        let mut list: Vec<String> = Vec::new();
        // SAFETY: the call gives each name to `add` before it returns.
        let _ = unsafe {
            EnumUILanguagesW(
                Some(add),
                MUI_LANGUAGE_NAME,
                &mut list as *mut Vec<String> as isize,
            )
        };
        list
    }

    pub fn system_languages() -> Vec<String> {
        let mut count = 0u32;
        let mut size = 0u32;
        // SAFETY: the first call only gives the size of the list.
        let asked =
            unsafe { GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut count, None, &mut size) };
        if asked.is_err() || size == 0 {
            return Vec::new();
        }
        let mut buffer = vec![0u16; size as usize];
        // SAFETY: the buffer has the size that the first call gave.
        let read = unsafe {
            GetUserPreferredUILanguages(
                MUI_LANGUAGE_NAME,
                &mut count,
                Some(PWSTR(buffer.as_mut_ptr())),
                &mut size,
            )
        };
        if read.is_err() {
            return Vec::new();
        }
        // A list of names, each ended by a 0, and the list ended by a second 0.
        buffer
            .split(|c| *c == 0)
            .filter(|name| !name.is_empty())
            .map(String::from_utf16_lossy)
            .collect()
    }
}

#[cfg(target_os = "macos")]
mod platform {
    use objc2::rc::Retained;
    use objc2::runtime::AnyObject;
    use objc2::{ClassType, msg_send};
    use objc2_foundation::{NSArray, NSBundle, NSString, NSUserDefaults};

    /// The key of the languages in the settings of macOS.
    fn key() -> Retained<NSString> {
        // Not UI text: a key of the settings of macOS.
        NSString::from_str("AppleLanguages")
    }

    fn strings(value: Option<Retained<AnyObject>>) -> Option<Vec<String>> {
        let array = value?.downcast::<NSArray>().ok()?;
        let mut out = Vec::new();
        for index in 0..array.count() {
            if let Ok(text) = array.objectAtIndex(index).downcast::<NSString>() {
                out.push(text.to_string());
            }
        }
        Some(out)
    }

    /// The identifier of the bundle of the app, or `None` outside a bundle.
    ///
    /// `+[NSBundle mainBundle]` can return `nil`, for example for a command-line tool that
    /// macOS cannot open as a bundle. `NSBundle::mainBundle` of `objc2-foundation` panics on
    /// `nil`, so this sends the message itself and takes `nil` as "no bundle".
    fn bundle_id() -> Option<Retained<NSString>> {
        // SAFETY: `+[NSBundle mainBundle]` takes no argument and returns an `NSBundle` or `nil`.
        let bundle: Option<Retained<NSBundle>> =
            unsafe { msg_send![NSBundle::class(), mainBundle] };
        bundle?.bundleIdentifier()
    }

    pub fn system_languages() -> Vec<String> {
        let defaults = NSUserDefaults::standardUserDefaults();
        // Not UI text: the domain of the settings of the system.
        let global = defaults.persistentDomainForName(&NSString::from_str("NSGlobalDomain"));
        global
            .and_then(|domain| strings(domain.objectForKey(&key())))
            .unwrap_or_default()
    }

    /// The languages of the app in the settings of the system, if the user set them.
    pub fn app_languages() -> Option<Vec<String>> {
        let defaults = NSUserDefaults::standardUserDefaults();
        let id = bundle_id()?;
        let domain = defaults.persistentDomainForName(&id)?;
        strings(domain.objectForKey(&key())).filter(|l| !l.is_empty())
    }

    /// Writes the language of the app into the settings of the system, as System Settings
    /// does for the language of an app. `None` removes it.
    pub fn set_app_language(language: Option<&str>) {
        if bundle_id().is_none() {
            return;
        }
        let defaults = NSUserDefaults::standardUserDefaults();
        match language {
            Some(language) => {
                let list = NSArray::from_retained_slice(&[NSString::from_str(language)]);
                // SAFETY: an array of strings is a value of the settings.
                unsafe { defaults.setObject_forKey(Some(&list), &key()) };
            }
            None => defaults.removeObjectForKey(&key()),
        }
    }
}

#[cfg(test)]
#[path = "languages_tests.rs"]
mod tests;
