#![cfg(target_os = "linux")]

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::time::{Duration, Instant};

use ryn_api::ListenAddress;
use ryn_server::ServerConfig;

fn command(home: &Path, data_home: Option<&Path>, args: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_ryn-server"));
    command
        .args(args)
        .env("HOME", home)
        .env_remove("XDG_DATA_HOME")
        .env_remove("XDG_CACHE_HOME");
    if let Some(folder) = data_home {
        command.env("XDG_DATA_HOME", folder);
    }
    command
}

fn output(home: &Path, data_home: Option<&Path>, args: &[&str]) -> Output {
    command(home, data_home, args).output().unwrap()
}

struct Running(Child);

impl Running {
    fn start(home: &Path, data_home: Option<&Path>, app_support: &Path) -> Running {
        ServerConfig {
            enabled: true,
            listen: ListenAddress::ThisMac,
            port: 0,
            ..ServerConfig::default()
        }
        .save(app_support)
        .unwrap();
        let child = command(home, data_home, &["run"])
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        let running = Running(child);
        let socket = ryn_server::socket_path(app_support);
        let end = Instant::now() + Duration::from_secs(60);
        while std::os::unix::net::UnixStream::connect(&socket).is_err() {
            assert!(Instant::now() < end, "the server does not listen");
            std::thread::sleep(Duration::from_millis(50));
        }
        running
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn default_folder(home: &Path) -> PathBuf {
    home.join(".local/share/readwyn")
}

#[test]
fn a_command_finds_the_server_that_does_not_have_the_data_folder_of_the_shell() {
    let home = tempfile::tempdir().unwrap();
    let data_home = home.path().join("data");
    let _server = Running::start(home.path(), None, &default_folder(home.path()));
    for args in [&["status"][..], &["code"], &["devices"]] {
        let output = output(home.path(), Some(&data_home), args);
        assert!(output.status.success(), "{args:?}: {output:?}");
    }
    assert!(!data_home.exists());
}

#[test]
fn a_command_finds_the_server_with_the_data_folder_of_the_shell() {
    let home = tempfile::tempdir().unwrap();
    let data_home = home.path().join("data");
    let _server = Running::start(home.path(), Some(&data_home), &data_home.join("readwyn"));
    let output = output(home.path(), Some(&data_home), &["status"]);
    assert!(output.status.success(), "{output:?}");
    assert!(!default_folder(home.path()).exists());
}

#[test]
fn a_command_without_a_server_names_the_folders_and_makes_none() {
    let home = tempfile::tempdir().unwrap();
    let data_home = home.path().join("data");
    let output = output(home.path(), Some(&data_home), &["status"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let message = String::from_utf8(output.stderr).unwrap();
    for folder in [data_home.join("readwyn"), default_folder(home.path())] {
        assert!(message.contains(folder.to_str().unwrap()), "{message}");
        assert!(!folder.exists(), "{}", folder.display());
    }
}
