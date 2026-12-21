use super::*;

/// The command starts its own program file with `--cli-host` and nothing else: it never
/// looks a name up on the `PATH` (`docs/engine/cli.md`, "The defences of the command host").
#[test]
fn the_command_host_is_this_program_with_one_fixed_argument() {
    let program = program().unwrap();
    assert_eq!(program, std::env::current_exe().unwrap());
    assert!(program.is_absolute(), "{}", program.display());
    let command = start_command(&program);
    assert_eq!(command.get_program(), program.as_os_str());
    let args: Vec<&std::ffi::OsStr> = command.get_args().collect();
    assert_eq!(args, [std::ffi::OsStr::new("--cli-host")]);
    // No variable of the command changes the program that runs.
    assert_eq!(command.get_envs().count(), 0);
    // The command host keeps no folder of the command busy.
    #[cfg(unix)]
    assert_eq!(command.get_current_dir(), Some(Path::new("/")));
    #[cfg(windows)]
    assert_eq!(command.get_current_dir(), program.parent());
}

/// The files of the command close at `exec`, not before: a program that does not start is
/// an error of the start, not a start that never opens its socket.
#[cfg(unix)]
#[test]
fn a_program_that_does_not_start_is_an_error_of_the_start() {
    let error = start_command(Path::new("/nonexistent/readwyn"))
        .spawn()
        .unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::NotFound);
}

#[test]
fn the_program_runs_as_the_command_host_only_with_its_argument() {
    let args = |list: &[&str]| -> Vec<String> { list.iter().map(|a| (*a).to_owned()).collect() };
    assert!(wanted(&args(&["/usr/bin/readwyn", "--cli-host"])));
    assert!(!wanted(&args(&["/usr/bin/readwyn", "--cli", "--cli-host"])));
    assert!(!wanted(&args(&["/usr/bin/readwyn"])));
}

#[test]
fn the_idle_time_is_two_minutes_unless_the_variable_says_otherwise() {
    assert_eq!(idle_time(None), Duration::from_secs(120));
    assert_eq!(idle_time(Some("2")), Duration::from_secs(2));
    assert_eq!(idle_time(Some(" 30 ")), Duration::from_secs(30));
    assert_eq!(idle_time(Some("soon")), Duration::from_secs(120));
    // A command must have the time to connect, and no command host runs on for ever.
    assert_eq!(idle_time(Some("0")), Duration::from_secs(1));
    assert_eq!(idle_time(Some("99999999")), Duration::from_secs(3600));
}

#[test]
fn the_holder_names_the_command_host_with_its_process() {
    assert_eq!(Holder::App.name(), "app");
    assert_eq!(Holder::App.pid(), None);
    assert_eq!(Holder::CommandHost(42).name(), "command-host");
    assert_eq!(Holder::CommandHost(42).pid(), Some(42));
}

#[test]
fn a_stop_request_keeps_its_first_reason() {
    let request = StopRequest::default();
    assert_eq!(request.wait(Duration::from_millis(1)), None);
    request.ask(Stop::Asked);
    request.ask(Stop::Idle);
    assert_eq!(request.wait(Duration::from_millis(1)), Some(Stop::Asked));
}

/// A command host that exits before it holds the libraries adds its lines at the end of the
/// log: it never cuts the log of the command host that holds them.
#[test]
fn a_command_host_that_exits_keeps_the_log_of_the_holder() {
    let dir = tempfile::tempdir().unwrap();
    let mut holder = Log::new(dir.path());
    holder.line("holder starts");
    holder.hold();
    holder.line("holder holds the libraries");
    {
        let mut other = Log::new(dir.path());
        other.line("another process holds the libraries: the command host exits");
    }
    holder.line("holder stops");
    let text = std::fs::read_to_string(dir.path().join(LOG)).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 4, "{text}");
    assert!(lines[0].ends_with("holder starts"));
    assert!(lines[2].ends_with("the command host exits"));
    assert!(lines[3].ends_with("holder stops"));
    assert!(!text.contains('\0'));
}

/// On Windows, the standard handles of a command are not inheritable once it starts the
/// command host: the command host keeps no pipe of a script open.
#[cfg(windows)]
#[test]
fn the_standard_handles_of_the_command_are_not_inherited() {
    use std::os::windows::io::AsRawHandle;
    use windows::Win32::Foundation::{GetHandleInformation, HANDLE, HANDLE_FLAG_INHERIT};
    keep_standard_handles();
    for raw in [
        std::io::stdin().as_raw_handle(),
        std::io::stdout().as_raw_handle(),
        std::io::stderr().as_raw_handle(),
    ] {
        let mut flags = 0u32;
        // SAFETY: a handle of this process, and a valid place for the flags.
        if !raw.is_null() && unsafe { GetHandleInformation(HANDLE(raw), &mut flags) }.is_ok() {
            assert_eq!(flags & HANDLE_FLAG_INHERIT.0, 0, "{raw:?}");
        }
    }
}
