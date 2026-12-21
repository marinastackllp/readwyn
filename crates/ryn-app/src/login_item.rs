//! The background server as a login item of the app.
//!
//! In `Readwyn.app`, the background server is the launch agent
//! `Contents/Library/LaunchAgents/com.readwyn.Readwyn.agent.plist` (`BUNDLE_LABEL`), which
//! runs the binary of the app with `--server`. The app registers it with `SMAppService`
//! (macOS 13 and later): macOS then starts it, shows its own notice that Readwyn added a
//! background item, and starts it again at each login. The path of the executable tells
//! whether the app is in a bundle (`app_bundle`). Outside an app bundle, or before macOS
//! 13, the app writes an agent with the label `LABEL` (`com.readwyn.Readwyn.server`) to
//! `~/Library/LaunchAgents` and loads it with `launchctl`; never in the App Sandbox, which
//! refuses `launchctl bootstrap` ("Operation not permitted"). In the sandbox, without
//! `SMAppService` the switch fails with `login-item-needs-macos-13`, and outside a bundle
//! it fails with `login-item-needs-bundle`.
//!
//! The two agents have different labels because Background Task Management (BTM) keys a
//! background item by its label (`8.<label>` in `sudo sfltool dumpbtm`). An agent in
//! `~/Library/LaunchAgents/` with the label of the bundle keeps its record after its plist
//! is gone, and after an unregister its record is disabled: `SMAppService` `register` then
//! fails with "Operation not permitted", and smd logs "Job is not allowed to bootstrap".
//! While that job is loaded, `register` succeeds, but launchd keeps that job: the agent of
//! the bundle then never starts, and the switch fails with `client-server-did-not-start`. Only
//! `sfltool resetbtm` and a restart remove such a record.
//!
//! If the status after the registration is RequiresApproval, the app opens System
//! Settings, and the switch fails with `login-item-needs-approval`. The plist
//! (`macos/server-agent.plist`) has `KeepAlive` with `SuccessfulExit` false: macOS starts
//! the agent again after a crash, not
//! after "Turn off Readwyn server". Its `ProcessType` is `Standard`: macOS can throttle the
//! agent as a background process. `Background` is not used: the calls of the app go
//! through the socket of the agent, and a throttled server makes the app slow.
//!
//! On Linux, the background server starts at login through the autostart of the
//! desktop (the freedesktop autostart specification): the app writes the entry
//! `com.readwyn.Readwyn.server.desktop` to `$XDG_CONFIG_HOME/autostart` (default
//! `~/.config/autostart`). When the user turns on Readwyn server, the app also starts the
//! server at once, in a process group of its own.
//!
//! On Windows, the background server starts at login through the `StartupTask`
//! `ReadwynServer` of the package (the manifest of `tools/make-windows-packages`). The task
//! is off until the user turns on Readwyn server. Then the app enables the task
//! (`StartupTask::RequestEnableAsync`) and starts the server at once, detached from itself
//! (`DETACHED_PROCESS`, `CREATE_NEW_PROCESS_GROUP`). "Turn off Readwyn server" disables the
//! task. If the user turned the task off in Settings › Apps › Startup, Windows keeps it
//! off: the server starts now, and not at login. Outside the package, no startup task
//! exists: the server starts now, and not at login.

#[cfg(target_os = "macos")]
use std::path::Path;
#[cfg(unix)]
use std::path::PathBuf;
#[cfg(unix)]
use std::process::Command;

use ryn_api::{ApiError, ApiResult};

/// The error of a start of the server that the system refused. The words of the system go to
/// the log (`docs/ui/text.md`, "Messages of failure").
fn not_running(error: impl std::fmt::Display) -> ApiError {
    log::warn!("Readwyn server did not start: {error}");
    ApiError::other(ryn_text::text!("login-item-not-running"))
}

/// The error of a file of the start or the stop of the server at `path`: the message of its
/// fault, else the error of a start that the system refused.
#[cfg(unix)]
fn file_error(path: &std::path::Path, error: std::io::Error) -> ApiError {
    match ryn_api::fault::Fault::of_io(path, &error) {
        Some(fault) => fault.error(),
        None => not_running(format_args!("{}: {error}", path.display())),
    }
}

/// The label of the launch agent that the app writes to `~/Library/LaunchAgents` outside
/// an app bundle, and the name of its plist. On Linux, the name of the autostart entry.
#[cfg(unix)]
pub const LABEL: &str = "com.readwyn.Readwyn.server";

/// The label of the launch agent of `Readwyn.app`
/// (`Contents/Library/LaunchAgents/com.readwyn.Readwyn.agent.plist`), and the name of its
/// plist. It is not [`LABEL`]: Background Task Management keys an agent by its label, and
/// the record of an agent in `~/Library/LaunchAgents` with the same label stays after its
/// plist is gone. macOS then refuses the agent of the bundle ("Job is not allowed to
/// bootstrap").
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

/// The app bundle that holds `executable`: the folder `<name>.app` if the executable is
/// `<name>.app/Contents/MacOS/<file>`. `None` for a binary outside a bundle, for
/// example a test binary or `cargo run`.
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
    /// Neither way works. The text tells the user why.
    Unavailable(&'static str),
}

/// The way to register: `SMAppService` for an app bundle (macOS 13 and later), whatever
/// the status that `SMAppService` reports before the registration. `launchctl` outside a
/// bundle and before macOS 13, but never in the App Sandbox: the sandbox refuses
/// `launchctl bootstrap`.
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

// The `msg_send!` macro of objc 0.2 tests the old `cargo-clippy` feature.
#[cfg(target_os = "macos")]
mod mac {
    use std::ffi::CStr;

    use objc::runtime::{BOOL, Class, NO, Object};
    use objc::{msg_send, sel, sel_impl};
    use ryn_api::{ApiError, ApiResult};

    #[link(name = "ServiceManagement", kind = "framework")]
    unsafe extern "C" {}

    type Id = *mut Object;

    /// `SMAppServiceStatus`.
    const NOT_REGISTERED: isize = 0;
    const NOT_FOUND: isize = 3;
    const REQUIRES_APPROVAL: isize = 2;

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

    /// True if macOS has `SMAppService` (macOS 13 and later).
    pub fn available() -> bool {
        Class::get("SMAppService").is_some()
    }

    /// Registers (`on`) or unregisters the agent of the app bundle with `SMAppService`.
    /// The status before the call does not decide anything: after `sfltool resetbtm`,
    /// for example, the status is NotFound until the registration.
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
            if ok == NO {
                // An agent that macOS does not have is unregistered already.
                if !on && (before == NOT_FOUND || before == NOT_REGISTERED) {
                    return Ok(());
                }
                // The words of macOS are in the line above: the user reads a message of
                // `locales/` (`docs/ui/text.md`, "Messages of failure").
                return Err(ApiError::other(if on {
                    ryn_text::text!("login-item-not-started")
                } else {
                    ryn_text::text!("login-item-not-stopped")
                }));
            }
            if on && after == REQUIRES_APPROVAL {
                let _: () = msg_send![class, openSystemSettingsLoginItems];
                return Err(ApiError::other(ryn_text::text!(
                    "login-item-needs-approval"
                )));
            }
            Ok(())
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

/// The autostart entry that runs `executable --server` at login. The desktop does not
/// show it in its menus.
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
impl ryn_client::Agent for LoginItem {
    fn register(&self) -> ApiResult<()> {
        use std::os::unix::process::CommandExt;
        let path = autostart_path()
            .ok_or_else(|| ApiError::other(ryn_text::text!("login-item-no-home")))?;
        let exe = std::env::current_exe().map_err(not_running)?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| file_error(parent, e))?;
        }
        std::fs::write(&path, autostart_entry(&exe.to_string_lossy()))
            .map_err(|e| file_error(&path, e))?;
        // The autostart runs the server at the next login; this login starts it now, in a
        // process group of its own, so that it runs after the app quits.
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

#[cfg(all(test, target_os = "macos"))]
#[path = "login_item_mac_tests.rs"]
mod mac_tests;

/// The `StartupTask` of the package (`tools/make-windows-packages`): Windows starts the
/// background server at login while it is on.
#[cfg(windows)]
const STARTUP_TASK: &str = "ReadwynServer";

#[cfg(windows)]
fn startup_task() -> windows::core::Result<windows::ApplicationModel::StartupTask> {
    windows::ApplicationModel::StartupTask::GetAsync(&windows::core::HSTRING::from(STARTUP_TASK))?
        .get()
}

/// Windows: the start at login is the `StartupTask` of the package. A build outside the
/// package has no startup task: the server starts now, and not at login.
#[cfg(windows)]
impl ryn_client::Agent for LoginItem {
    fn register(&self) -> ApiResult<()> {
        use std::os::windows::process::CommandExt;
        /// `DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP`: the server keeps running after the
        /// app quits.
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
            })?;
        }
        Ok(())
    }
}
