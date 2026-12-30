use super::*;

#[cfg(unix)]
fn os(code: i32) -> io::Error {
    io::Error::from_raw_os_error(code)
}

#[cfg(unix)]
#[test]
fn a_full_disk_has_the_message_of_a_full_disk() {
    let error = io_error(Path::new("/x/settings.json"), &os(libc::ENOSPC));
    assert_eq!(error.kind, ErrorKind::Io);
    assert_eq!(error.message, text!("fault-disk-full"));
    assert!(!error.message.contains("os error"));
}

#[cfg(unix)]
#[test]
fn each_code_of_the_system_has_its_fault() {
    let path = Path::new("/");
    for (code, fault) in [
        (libc::ENOSPC, Fault::DiskFull),
        (libc::EDQUOT, Fault::DiskFull),
        (libc::EIO, Fault::DiskError),
        (libc::EACCES, Fault::NoAccess),
        (libc::EPERM, Fault::NoAccess),
        (libc::EROFS, Fault::ReadOnly),
        (libc::ENOMEM, Fault::LowMemory),
    ] {
        assert_eq!(Fault::of_io(path, &os(code)), Some(fault), "{code}");
    }
    assert_eq!(Fault::of_io(path, &os(libc::EINVAL)), None);
}

#[cfg(unix)]
#[test]
fn on_an_e_reader_a_disk_error_is_an_unplug() {
    assert_eq!(
        Fault::of_device_io(&os(libc::EIO), Access::Read),
        Some(Fault::DeviceGone)
    );
    assert_eq!(
        Fault::of_device_io(&os(libc::ENOENT), Access::Read),
        Some(Fault::DeviceGone)
    );
    assert_eq!(
        Fault::of_device_io(&os(libc::EROFS), Access::Write),
        Some(Fault::DeviceReadOnly)
    );
    let error = device_io_error(
        Path::new("/Volumes/KOBOeReader/x"),
        &os(libc::EIO),
        Access::Read,
    );
    assert_eq!(error.kind, ErrorKind::NotConnected);
    assert_eq!(error.message, text!("fault-device-gone"));
}

#[cfg(any(unix, windows))]
#[test]
fn only_the_error_of_an_e_reader_says_that_the_e_reader_left() {
    #[cfg(unix)]
    let codes = [libc::ENXIO, libc::ENODEV];
    // ERROR_NOT_READY, ERROR_DEVICE_NOT_CONNECTED.
    #[cfg(windows)]
    let codes = [21, 1167];
    for code in codes {
        let error = io::Error::from_raw_os_error(code);
        assert_eq!(
            io_error(Path::new("/"), &error).message,
            text!("fault-folder-gone"),
            "{code}"
        );
        for access in [Access::Read, Access::Write] {
            assert_eq!(
                Fault::of_device_io(&error, access),
                Some(Fault::DeviceGone),
                "{code}"
            );
        }
    }
}

#[test]
fn a_refused_read_of_an_e_reader_says_that_it_does_not_read() {
    let mut refusals = vec![io::Error::from(io::ErrorKind::PermissionDenied)];
    #[cfg(unix)]
    refusals.extend([os(libc::EACCES), os(libc::EPERM)]);
    // ERROR_ACCESS_DENIED.
    #[cfg(windows)]
    refusals.push(io::Error::from_raw_os_error(5));
    for error in refusals {
        assert_eq!(
            Fault::of_device_io(&error, Access::Read),
            Some(Fault::DeviceUnreadable),
            "{error:?}"
        );
        assert_eq!(
            Fault::of_device_io(&error, Access::Write),
            Some(Fault::DeviceReadOnly),
            "{error:?}"
        );
    }
}

#[test]
fn a_missing_file_tells_whether_its_folder_is_gone() {
    let dir = tempfile::tempdir().unwrap();
    let missing = io::Error::from(io::ErrorKind::NotFound);
    assert_eq!(
        Fault::of_io(&dir.path().join("log.jsonl"), &missing),
        Some(Fault::FileGone)
    );
    assert_eq!(
        Fault::of_io(&dir.path().join("gone/log.jsonl"), &missing),
        Some(Fault::FolderGone)
    );
}

#[test]
fn the_message_of_an_unknown_error_has_no_path_and_no_words_of_the_system() {
    let path = Path::new("/x/a.json");
    let unknown = io::Error::new(io::ErrorKind::InvalidData, "bad");
    for error in [
        io_error(path, &unknown),
        device_io_error(path, &unknown, Access::Read),
        device_io_error(path, &unknown, Access::Write),
    ] {
        assert_eq!(error.kind, ErrorKind::Io);
        assert_eq!(error.message, text!("fault-file-failed"));
        assert!(!is_file_fault(&error.message));
    }
}

#[test]
fn every_fault_has_a_message_and_a_kind() {
    let mut messages = std::collections::BTreeSet::new();
    for fault in Fault::ALL {
        let error = fault.error();
        assert!(error.message.ends_with('.'), "{fault:?}: {}", error.message);
        assert!(!error.message.contains('{'), "{fault:?}");
        assert!(
            messages.insert(error.message),
            "{fault:?}: a message of its own"
        );
    }
    assert_eq!(Fault::NetworkLost.kind(), ErrorKind::Network);
    assert_eq!(Fault::DeviceGone.kind(), ErrorKind::NotConnected);
    assert_eq!(Fault::DiskFull.kind(), ErrorKind::Io);
}

#[test]
fn the_message_of_every_fault_says_what_happened_and_what_to_do() {
    for fault in Fault::ALL {
        let message = fault.message();
        let sentences = message.split(". ").count();
        assert!(
            sentences >= 2,
            "{fault:?}: what happened, then what to do: {message}"
        );
        assert!(
            message.to_lowercase().contains("try again"),
            "{fault:?}: the step can run again: {message}"
        );
    }
}

#[test]
fn all_has_every_fault() {
    for fault in Fault::ALL {
        // A new fault does not compile here until it is in `Fault::ALL` too.
        let at = match fault {
            Fault::DiskFull => 0,
            Fault::DiskError => 1,
            Fault::NoAccess => 2,
            Fault::ReadOnly => 3,
            Fault::FolderGone => 4,
            Fault::FileGone => 5,
            Fault::FileInUse => 6,
            Fault::LowMemory => 7,
            Fault::FileFailed => 8,
            Fault::NetworkLost => 9,
            Fault::NetworkSlow => 10,
            Fault::NetworkOffline => 11,
            Fault::NetworkPortal => 12,
            Fault::DeviceGone => 13,
            Fault::DeviceReadOnly => 14,
            Fault::DeviceUnreadable => 15,
        };
        assert_eq!(Fault::ALL[at], fault);
    }
}
