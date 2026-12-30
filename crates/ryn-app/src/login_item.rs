#[cfg(target_os = "macos")]
use std::path::Path;
#[cfg(unix)]
use std::path::PathBuf;
#[cfg(unix)]
use std::process::Command;

use ryn_api::{ApiError, ApiResult};

fn not_running(error: impl std::fmt::Display) -> ApiError {
    log::warn!("Readwyn server did not start: {error}");
    ApiError::other(ryn_text::text!("login-item-not-running"))
        .marked(ryn_api::ErrorMark::SaysWhatFailed)
}

#[cfg(unix)]
fn file_error(path: &std::path::Path, error: std::io::Error) -> ApiError {
    match ryn_api::fault::Fault::of_io(path, &error) {
        Some(fault) => fault.error(),
        None => not_running(format_args!("{}: {error}", path.display())),
    }
}

#[cfg(unix)]
pub const LABEL: &str = "com.readwyn.Readwyn.server";

/// Not [`LABEL`]: Background Task Management keys an agent by its label, and keeps the record of an
/// agent in `~/Library/LaunchAgents` after its plist is gone. macOS then refuses the agent of the
/// bundle ("Job is not allowed to bootstrap").
#[cfg(target_os = "macos")]
pub const BUNDLE_LABEL: &str = "com.readwyn.Readwyn.agent";

pub struct LoginItem;

#[cfg(target_os = "macos")]
fn user_agent_plist(executable: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
	<key>Label</key>
	<string>{LABEL}</string>
	<key>ProgramArguments</key>
	<array>
		<string>{executable}</string>
		<string>--server</string>
	</array>
	<key>RunAtLoad</key>
	<true/>
	<key>KeepAlive</key>
	<dict>
		<key>SuccessfulExit</key>
		<false/>
	</dict>
	<key>LimitLoadToSessionType</key>
	<string>Aqua</string>
	<key>ProcessType</key>
	<string>Standard</string>
</dict>
</plist>
"#
    )
}

#[cfg(target_os = "macos")]
fn app_bundle(executable: &Path) -> Option<&Path> {
    let macos = executable.parent()?;
    let contents = macos.parent()?;
    let bundle = contents.parent()?;
    let name = bundle.file_name()?.to_str()?;
    let named = name.len() > ".app".len() && name.ends_with(".app");
    // Not UI text: the folders of an app bundle.
    (macos.file_name()? == "MacOS" && contents.file_name()? == "Contents" && named)
        .then_some(bundle)
}

#[cfg(target_os = "macos")]
#[derive(Debug, PartialEq, Eq)]
enum Registration {
    AppService,
    Launchctl,
    Unavailable(&'static str),
}

/// The App Sandbox refuses `launchctl bootstrap`.
#[cfg(target_os = "macos")]
fn registration(in_bundle: bool, app_service: bool, sandboxed: bool) -> Registration {
    match (in_bundle, app_service, sandboxed) {
        (true, true, _) => Registration::AppService,
        (_, _, false) => Registration::Launchctl,
        (true, false, true) => {
            Registration::Unavailable(ryn_text::text!("login-item-needs-macos-13"))
        }
        (false, _, true) => Registration::Unavailable(ryn_text::text!("login-item-needs-bundle")),
    }
}

#[cfg(target_os = "macos")]
fn user_agent_path() -> Option<PathBuf> {
    let home = std::env::var_os("HOME")?;
    Some(
        PathBuf::from(home)
            .join("Library/LaunchAgents")
            .join(format!("{LABEL}.plist")),
    )
}

#[cfg(target_os = "macos")]
fn uid() -> u32 {
    // SAFETY: getuid has no preconditions.
    unsafe { libc::getuid() }
}

#[cfg(target_os = "macos")]
fn this_registration() -> ApiResult<Registration> {
    let exe = std::env::current_exe().map_err(not_running)?;
    Ok(registration(
        app_bundle(&exe).is_some(),
        mac::available(),
        ryn_core::access::sandboxed(),
    ))
}

#[cfg(target_os = "macos")]
fn load_user_agent() -> ApiResult<()> {
    let path =
        user_agent_path().ok_or_else(|| ApiError::other(ryn_text::text!("login-item-no-home")))?;
    let exe = std::env::current_exe().map_err(not_running)?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| file_error(parent, e))?;
    }
    std::fs::write(&path, user_agent_plist(&exe.to_string_lossy()))
        .map_err(|e| file_error(&path, e))?;
    let _ = Command::new("/bin/launchctl")
        .args(["bootout", &format!("gui/{}/{LABEL}", uid())])
        .output();
    let out = Command::new("/bin/launchctl")
        .args(["bootstrap", &format!("gui/{}", uid())])
        .arg(&path)
        .output()
        .map_err(not_running)?;
    if !out.status.success() {
        return Err(not_running(format_args!(
            // Not UI text: the words of launchctl, for the log.
            "launchctl: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    Ok(())
}

#[cfg(target_os = "macos")]
impl ryn_client::Agent for LoginItem {
    fn register(&self) -> ApiResult<()> {
        match this_registration()? {
            Registration::AppService => mac::register(true),
            Registration::Launchctl => load_user_agent(),
            Registration::Unavailable(text) => Err(ApiError::other(text)),
        }
    }

    fn is_loaded(&self) -> bool {
        let label = match this_registration() {
            Ok(Registration::AppService) => BUNDLE_LABEL,
            _ => LABEL,
        };
        Command::new("/bin/launchctl")
            .args(["print", &format!("gui/{}/{label}", uid())])
            .output()
            .is_ok_and(|out| out.status.success())
    }

    fn unregister(&self) -> ApiResult<()> {
        match this_registration()? {
            Registration::AppService => mac::register(false),
            Registration::Launchctl => {
                if let Some(path) = user_agent_path().filter(|p| p.exists()) {
                    let _ = Command::new("/bin/launchctl")
                        .args(["bootout", &format!("gui/{}/{LABEL}", uid())])
                        .output();
                    let _ = std::fs::remove_file(path);
                }
                Ok(())
            }
            Registration::Unavailable(_) => Ok(()),
        }
    }
}

#[cfg(any(target_os = "macos", test))]
mod sm_app_service_status {
    pub const NOT_REGISTERED: isize = 0;
    pub const REQUIRES_APPROVAL: isize = 2;
    pub const NOT_FOUND: isize = 3;
}

#[cfg(any(target_os = "macos", test))]
#[derive(Debug, PartialEq, Eq)]
enum AppServiceEnd {
    Done,
    NeedsApproval,
    NotStarted,
    NotStopped,
}

#[cfg(any(target_os = "macos", test))]
fn app_service_end(on: bool, ok: bool, before: isize, after: isize) -> AppServiceEnd {
    if on && after == sm_app_service_status::REQUIRES_APPROVAL {
        return AppServiceEnd::NeedsApproval;
    }
    if !ok {
        if !on
            && (before == sm_app_service_status::NOT_FOUND
                || before == sm_app_service_status::NOT_REGISTERED)
        {
            return AppServiceEnd::Done;
        }
        return if on {
            AppServiceEnd::NotStarted
        } else {
            AppServiceEnd::NotStopped
        };
    }
    AppServiceEnd::Done
}

#[cfg(target_os = "macos")]
mod mac {
    use std::ffi::CStr;

    use objc::runtime::{BOOL, Class, NO, Object};
    use objc::{msg_send, sel, sel_impl};
    use ryn_api::{ApiError, ApiResult};

    use super::{AppServiceEnd, app_service_end};

    #[link(name = "ServiceManagement", kind = "framework")]
    unsafe extern "C" {}

    type Id = *mut Object;

    fn string(text: &str) -> Id {
        let text = std::ffi::CString::new(text)
            .expect("the only text is the plist name, a constant without NUL");
        // SAFETY: NSString copies the C string.
        unsafe { msg_send![objc::class!(NSString), stringWithUTF8String: text.as_ptr()] }
    }

    fn message(error: Id) -> String {
        if error.is_null() {
            // Not UI text: the words of the log of a failure without an error of macOS.
            return "no error".into();
        }
        // SAFETY: `error` is an NSError; its description is an NSString.
        unsafe {
            let text: Id = msg_send![error, localizedDescription];
            let utf8: *const std::ffi::c_char = msg_send![text, UTF8String];
            CStr::from_ptr(utf8).to_string_lossy().into_owned()
        }
    }

    pub fn available() -> bool {
        Class::get("SMAppService").is_some()
    }

    /// The status before the call decides nothing: after `sfltool resetbtm`, it is NotFound until
    /// the registration.
    pub fn register(on: bool) -> ApiResult<()> {
        let Some(class) = Class::get("SMAppService") else {
            return Err(ApiError::other(ryn_text::text!(
                "login-item-needs-macos-13"
            )));
        };
        let name = format!("{}.plist", super::BUNDLE_LABEL);
        // SAFETY: SMAppService exists on macOS 13 and later, checked above.
        unsafe {
            let service: Id = msg_send![class, agentServiceWithPlistName: string(&name)];
            if service.is_null() {
                log::warn!("Readwyn server: SMAppService has no agent {name}");
                return Err(ApiError::other(ryn_text::text!("login-item-not-found")));
            }
            let before: isize = msg_send![service, status];
            let mut error: Id = std::ptr::null_mut();
            let ok: BOOL = if on {
                msg_send![service, registerAndReturnError: &mut error]
            } else {
                msg_send![service, unregisterAndReturnError: &mut error]
            };
            let after: isize = msg_send![service, status];
            eprintln!(
                "Readwyn server: SMAppService {} {name}: status {before} before, {after} after, {}",
                if on { "register" } else { "unregister" },
                if ok == NO {
                    message(error)
                } else {
                    "ok".into()
                }
            );
            match app_service_end(on, ok != NO, before, after) {
                AppServiceEnd::Done => Ok(()),
                AppServiceEnd::NeedsApproval => {
                    let _: () = msg_send![class, openSystemSettingsLoginItems];
                    Err(ApiError::other(ryn_text::text!(
                        "login-item-needs-approval"
                    )))
                }
                AppServiceEnd::NotStarted => {
                    Err(ApiError::other(ryn_text::text!("login-item-not-started"))
                        .marked(ryn_api::ErrorMark::SaysWhatFailed))
                }
                AppServiceEnd::NotStopped => {
                    Err(ApiError::other(ryn_text::text!("login-item-not-stopped"))
                        .marked(ryn_api::ErrorMark::SaysWhatFailed))
                }
            }
        }
    }
}

#[cfg(target_os = "linux")]
fn autostart_path() -> Option<PathBuf> {
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))?;
    Some(config.join("autostart").join(format!("{LABEL}.desktop")))
}

#[cfg(target_os = "linux")]
fn autostart_entry(executable: &str) -> String {
    let exec = if executable.contains([' ', '"', '\\']) {
        format!(
            "\"{}\"",
            executable.replace('\\', "\\\\").replace('"', "\\\"")
        )
    } else {
        executable.to_owned()
    };
    format!(
        // Not UI text: a desktop entry that the desktop does not show (NoDisplay).
        "[Desktop Entry]\n\
         Type=Application\n\
         Name=Readwyn server\n\
         Comment=Holds the libraries of Readwyn and lets the other devices connect.\n\
         Exec={exec} --server\n\
         Icon=com.readwyn.Readwyn\n\
         Terminal=false\n\
         NoDisplay=true\n\
         X-GNOME-Autostart-enabled=true\n"
    )
}

#[cfg(target_os = "linux")]
fn register_program(exe: &std::path::Path, entry: &std::path::Path) -> ApiResult<()> {
    use std::os::unix::process::CommandExt;
    let exe = ryn_api::child::executable(exe);
    if let Some(parent) = entry.parent() {
        std::fs::create_dir_all(parent).map_err(|e| file_error(parent, e))?;
    }
    std::fs::write(entry, autostart_entry(&exe.to_string_lossy()))
        .map_err(|e| file_error(entry, e))?;
    // The autostart runs the server only at the next login. The process group lets it run after
    // the app quits.
    Command::new(exe)
        .arg("--server")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .process_group(0)
        .spawn()
        .map_err(not_running)?;
    Ok(())
}

#[cfg(target_os = "linux")]
impl ryn_client::Agent for LoginItem {
    fn register(&self) -> ApiResult<()> {
        let path = autostart_path()
            .ok_or_else(|| ApiError::other(ryn_text::text!("login-item-no-home")))?;
        let exe = std::env::current_exe().map_err(not_running)?;
        register_program(&exe, &path)
    }

    fn is_loaded(&self) -> bool {
        autostart_path().is_some_and(|path| path.exists())
    }

    fn unregister(&self) -> ApiResult<()> {
        match autostart_path() {
            Some(path) if path.exists() => {
                std::fs::remove_file(&path).map_err(|e| file_error(&path, e))
            }
            _ => Ok(()),
        }
    }
}

#[cfg(all(test, target_os = "linux"))]
#[path = "login_item_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "login_item_app_service_tests.rs"]
mod app_service_tests;

#[cfg(all(test, target_os = "macos"))]
#[path = "login_item_mac_tests.rs"]
mod mac_tests;

/// The name is in `tools/make-windows-packages` too.
#[cfg(windows)]
const STARTUP_TASK: &str = "ReadwynServer";

#[cfg(windows)]
fn startup_task() -> windows::core::Result<windows::ApplicationModel::StartupTask> {
    windows::ApplicationModel::StartupTask::GetAsync(&windows::core::HSTRING::from(STARTUP_TASK))?
        .get()
}

/// A build outside the package has no startup task: the server starts now, and not at login.
#[cfg(windows)]
impl ryn_client::Agent for LoginItem {
    fn register(&self) -> ApiResult<()> {
        use std::os::windows::process::CommandExt;
        /// `DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP`.
        const DETACHED: u32 = 0x0000_0008 | 0x0000_0200;
        if let Ok(task) = startup_task() {
            let _ = task
                .RequestEnableAsync()
                .and_then(|operation| operation.get());
        }
        let exe = std::env::current_exe().map_err(not_running)?;
        std::process::Command::new(exe)
            .arg("--server")
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .creation_flags(DETACHED)
            .spawn()
            .map_err(not_running)?;
        Ok(())
    }

    fn is_loaded(&self) -> bool {
        use windows::ApplicationModel::StartupTaskState;
        startup_task()
            .and_then(|task| task.State())
            .is_ok_and(|state| {
                state == StartupTaskState::Enabled || state == StartupTaskState::EnabledByPolicy
            })
    }

    fn unregister(&self) -> ApiResult<()> {
        if let Ok(task) = startup_task() {
            task.Disable().map_err(|e| {
                log::warn!("Readwyn server did not stop: {e}");
                ApiError::other(ryn_text::text!("login-item-not-stopped"))
                    .marked(ryn_api::ErrorMark::SaysWhatFailed)
            })?;
        }
        Ok(())
    }
}
