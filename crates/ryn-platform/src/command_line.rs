//! The command-line program `readwyn-cli` on the `PATH` of a Mac (`docs/engine/cli.md`, "On the
//! PATH of a Mac"): the state of the link [`ryn_api::command_line::LINK`], and "Install…",
//! which makes it with the password of an administrator.

use std::path::{Path, PathBuf};
use std::time::Duration;

use ryn_api::command_line::LINK;
use ryn_api::{ApiError, ApiResult, CommandLine, CommandLineState};
use ryn_text::text;

/// The name of the program in `Contents/Helpers/` of the app (`tools/make-app`).
const PROGRAM: &str = "readwyn-cli";

/// The password dialog of macOS waits for the user: the install ends after this time.
const INSTALL_DEADLINE: Duration = Duration::from_secs(10 * 60);

/// `Contents/Helpers/readwyn-cli` of the app bundle that holds `exe`, if it is there. None for
/// a program outside a bundle, for example a build of cargo.
pub(crate) fn program_of(exe: &Path) -> Option<PathBuf> {
    let bundle = exe
        .ancestors()
        .find(|folder| folder.extension().is_some_and(|e| e == "app"))?;
    let program = bundle.join("Contents/Helpers").join(PROGRAM);
    program.symlink_metadata().is_ok().then_some(program)
}

/// What is at `link`: a link to `program` (also through other links), nothing, or another
/// file.
pub(crate) fn state_of(link: &Path, program: &Path) -> CommandLineState {
    if link.symlink_metadata().is_err() {
        return CommandLineState::Missing;
    }
    match (link.canonicalize(), program.canonicalize()) {
        (Ok(a), Ok(b)) if a == b => CommandLineState::Installed,
        _ => CommandLineState::Other,
    }
}

/// The program of this app and its link, or None outside a macOS app bundle: Linux,
/// Windows, and a build of cargo show no group "Command line" in Settings › Libraries.
pub fn status(sandboxed: bool) -> ApiResult<Option<CommandLine>> {
    if !cfg!(target_os = "macos") {
        return Ok(None);
    }
    let Some(program) = std::env::current_exe().ok().and_then(|e| program_of(&e)) else {
        return Ok(None);
    };
    Ok(Some(of(program, sandboxed)))
}

fn of(program: PathBuf, sandboxed: bool) -> CommandLine {
    let link = PathBuf::from(LINK);
    CommandLine {
        state: state_of(&link, &program),
        program,
        link,
        can_install: !sandboxed,
    }
}

/// Makes the link with `osascript` ([`install_script`]): macOS shows its dialog for the
/// password of an administrator. The script makes the folder (a new Mac with Apple silicon
/// has no `/usr/local/bin`) and the link with `ln -sf`, so it also replaces an `other`
/// link. A cancel of the dialog ([`cancelled`]) changes nothing and is no error. Another
/// failure gives `core-command-line-install-failed`, which shows in the message line of the
/// window. The install ends after `INSTALL_DEADLINE` (10 minutes).
pub fn install(sandboxed: bool) -> ApiResult<CommandLine> {
    let Some(current) = status(sandboxed)? else {
        return Err(ApiError::invalid(text!("core-command-line-not-in-app")));
    };
    if !current.can_install {
        return Err(ApiError::invalid(text!("core-command-line-sandboxed")));
    }
    let mut command = std::process::Command::new("/usr/bin/osascript");
    command
        .arg("-e")
        .arg(install_script(&current.program, &current.link));
    let failed = || {
        ApiError::new(
            ryn_api::ErrorKind::Io,
            text!("core-command-line-install-failed"),
        )
    };
    match ryn_api::child::run(&mut command, None, INSTALL_DEADLINE) {
        Ok(done) if done.status.success() => Ok(of(current.program, sandboxed)),
        Ok(done) if cancelled(&String::from_utf8_lossy(&done.stderr)) => Ok(current),
        Ok(_) | Err(_) => Err(failed()),
    }
}

/// The AppleScript that makes the folder of `link` and the link to `program` as root.
pub(crate) fn install_script(program: &Path, link: &Path) -> String {
    let folder = link.parent().unwrap_or(Path::new("/"));
    let shell = format!(
        "/bin/mkdir -p {} && /bin/ln -sf {} {}",
        ryn_api::command_line::shell_word(&folder.to_string_lossy()),
        ryn_api::command_line::shell_word(&program.to_string_lossy()),
        ryn_api::command_line::shell_word(&link.to_string_lossy()),
    );
    format!(
        // Not UI text: a command of AppleScript.
        "do shell script \"{}\" with administrator privileges",
        apple_string(&shell)
    )
}

/// The text of an AppleScript string literal: `\` and `"` escaped.
fn apple_string(text: &str) -> String {
    text.replace('\\', r"\\").replace('"', "\\\"")
}

/// True if `stderr` of `osascript` tells that the user cancelled the dialog: the error -128
/// of AppleScript ("User canceled.").
pub(crate) fn cancelled(stderr: &str) -> bool {
    stderr.contains("(-128)")
}

// The tests make links of Unix.
#[cfg(all(test, unix))]
#[path = "command_line_tests.rs"]
mod tests;
