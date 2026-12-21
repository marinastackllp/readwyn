use super::*;

#[test]
fn the_package_holds_the_app_its_listening_programs_the_licences_and_the_tiles() {
    let tiles = vec![
        "readwyn.ico".to_owned(),
        "StoreLogo.png".to_owned(),
        "Square44x44Logo.png".to_owned(),
    ];
    let entries = entries(Path::new("R"), Path::new("R/target/release"), &tiles);
    let to: Vec<&str> = entries.iter().map(|e| e.to.as_str()).collect();
    assert_eq!(
        to,
        [
            "readwyn.exe",
            "readwyn-cli.exe",
            r"licences\Readwyn.txt",
            "onnxruntime.dll",
            r"licences\onnxruntime\LICENSE",
            r"licences\onnxruntime\ThirdPartyNotices.txt",
            "espeak-ng.exe",
            r"licences\espeak-ng\COPYING",
            r"licences\espeak-ng\SOURCE.txt",
            r"licences\fonts\OFL-atkinsonhyperlegible.txt",
            r"licences\fonts\OFL-geist.txt",
            r"licences\fonts\OFL-lexend.txt",
            r"licences\fonts\OFL-literata.txt",
            r"licences\fonts\OFL-noto-tamil.txt",
            r"licences\fonts\OFL-noto-sans-cjk.txt",
            r"licences\fonts\OFL-noto-serif-cjk.txt",
            r"assets\Square44x44Logo.png",
            r"assets\StoreLogo.png",
        ]
    );
    assert_eq!(entries[0].from, Path::new("R/target/release/readwyn.exe"));
    assert_eq!(entries[0].part, Part::App);
    assert_eq!(
        entries[1].from,
        Path::new("R/target/release/readwyn-cli.exe")
    );
    assert_eq!(entries[1].part, Part::App);
    assert_eq!(entries[3].part, Part::Listening);
    assert_eq!(
        entries[6].from,
        Path::new("R/.tools/espeak/out/windows-x86_64/espeak-ng.exe")
    );
}

#[test]
fn the_test_copy_has_its_own_name() {
    assert_eq!(package_name("0.1.0.0", false), "Readwyn_0.1.0.0_x64.msix");
    assert_eq!(
        package_name("0.1.0.0", true),
        "Readwyn_0.1.0.0_x64-test.msix"
    );
}

/// A PE image of `subsystem`: the DOS header points at the PE signature at 0x80, and the
/// optional header (after the 20 bytes of the COFF header) holds the subsystem at 68.
fn pe(subsystem: u16) -> Vec<u8> {
    let mut bytes = vec![0u8; 0x80 + 4 + 20 + 70];
    bytes[..2].copy_from_slice(b"MZ");
    bytes[0x3c..0x40].copy_from_slice(&0x80u32.to_le_bytes());
    bytes[0x80..0x84].copy_from_slice(b"PE\0\0");
    let at = 0x80 + 4 + 20 + 68;
    bytes[at..at + 2].copy_from_slice(&subsystem.to_le_bytes());
    bytes
}

#[test]
fn the_program_of_the_package_is_a_program_of_the_desktop() {
    assert_eq!(pe_subsystem(&pe(2)), Some(2));
    assert!(is_desktop_program(&pe(2)));
    // A console program opens a console window beside the app.
    assert!(!is_desktop_program(&pe(3)));
    assert_eq!(pe_subsystem(b"not a program"), None);
}
