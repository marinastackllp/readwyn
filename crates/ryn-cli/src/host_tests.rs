use super::*;

#[test]
fn the_command_host_is_this_program_with_one_fixed_argument() {
    let program = program().unwrap();
    assert_eq!(program, std::env::current_exe().unwrap());
    assert!(program.is_absolute(), "{}", program.display());
    let command = start_command(&program);
    assert_eq!(command.get_program(), program.as_os_str());
    let args: Vec<&std::ffi::OsStr> = command.get_args().collect();
    assert_eq!(args, [std::ffi::OsStr::new("--cli-host")]);
    assert_eq!(command.get_envs().count(), 0);
    #[cfg(unix)]
    assert_eq!(command.get_current_dir(), Some(Path::new("/")));
    #[cfg(windows)]
    assert_eq!(command.get_current_dir(), program.parent());
}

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
    let args = |list: &[&str]| -> Vec<OsString> { list.iter().map(OsString::from).collect() };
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

#[cfg(unix)]
#[test]
fn a_command_whose_user_the_holder_does_not_know_names_the_administrator() {
    use ryn_client::NoAgent;
    use ryn_core::config::Paths;
    use ryn_core::{MemorySecrets, Services};
    use ryn_server::Peer;

    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(dir.path());
    let core = || {
        let services = Services {
            clock: Arc::new(ryn_store::SystemClock),
            secrets: Arc::new(MemorySecrets::default()),
            http: Arc::new(ryn_http::FakeHttp::new()),
            metadata_sources: Vec::new(),
            sync_services: Vec::new(),
            dictionaries: ryn_dict::Dictionaries::default(),
            speaker: Arc::new(ryn_speech::Silent),
        };
        Arc::new(Core::new(paths.clone(), services).unwrap())
    };
    let lock = LibraryLock::try_take(&paths.app_support).unwrap().unwrap();
    let clock = Arc::new(ryn_store::SystemClock);
    let server = Server::with_lock(core(), clock, lock, "Mac".into()).unwrap();
    let socket = ryn_server::socket_path(&paths.app_support);
    let listener = std::os::unix::net::UnixListener::bind(socket).unwrap();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let read = stream.try_clone().unwrap();
            server.serve(read, stream, Peer::Local { same_user: false });
        }
    });
    let finder = Finder {
        core: core(),
        identity: Identity {
            mac_id: "mac".into(),
            mac_name: "Mac".into(),
        },
        agent: Arc::new(NoAgent),
    };

    let error = finder
        .find_within(Duration::from_millis(300))
        .err()
        .unwrap();

    assert!(error.message.contains("administrator"), "{}", error.message);
    let error = stop(&finder.core, &finder.identity).unwrap_err();
    assert!(error.message.contains("administrator"), "{}", error.message);
}
