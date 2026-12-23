use super::*;
use ryn_api::ErrorKind;

const HOSTILE: &str = "cover\n%s%n{0}\u{202E}gnp.exe\u{1b}[31m.png";

#[test]
fn an_image_file_without_access_is_refused_with_its_clean_name() {
    let path = Path::new("/zoo/Chosen Names").join(HOSTILE);
    let error = image_file_error(
        &path,
        std::io::Error::from(std::io::ErrorKind::PermissionDenied),
    );
    let name = open_file::name_of(&path);
    assert_eq!(
        error.message,
        text!("core-open-no-access", name = name.as_str())
    );
    assert!(!error.message.contains("Chosen Names"), "{}", error.message);
    for hidden in ['\n', '\u{202E}', '\u{1b}'] {
        assert!(!error.message.contains(hidden), "{:?}", error.message);
    }
    assert!(error.message.contains("%s%n{0}"), "{:?}", error.message);
}

#[test]
fn a_missing_image_file_is_refused_with_its_clean_name() {
    let path = Path::new("/zoo").join(HOSTILE);
    let error = image_file_error(&path, std::io::Error::from(std::io::ErrorKind::NotFound));
    assert_eq!(error.kind, ErrorKind::NotFound);
    assert!(!error.message.contains('\n'), "{:?}", error.message);
}

#[cfg(unix)]
#[test]
fn a_disk_error_of_an_image_file_gives_the_message_of_the_fault() {
    let path = Path::new("/zoo/spine.jpg");
    let error = image_file_error(path, std::io::Error::from_raw_os_error(5));
    assert_eq!(error.message, ryn_api::fault::Fault::DiskError.message());
    assert!(!error.message.contains("os error"), "{}", error.message);
}
