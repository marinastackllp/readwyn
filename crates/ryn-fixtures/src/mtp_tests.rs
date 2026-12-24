use super::*;

#[test]
fn each_band_has_its_name_on_the_command_line() {
    for band in Band::ALL {
        assert_eq!(Band::parse(band.name()), Some(band));
    }
    assert_eq!(Band::parse("5.18"), None);
}

#[test]
fn a_kindle_device_holds_system_only_where_its_band_shows_it() {
    for band in Band::KINDLE {
        let folder = tempfile::tempdir().unwrap();
        write_device(band, folder.path()).unwrap();
        for path in [
            DUNE_PATH,
            DUNE_ANNOTATIONS,
            OTHER_PATH,
            PDF_PATH,
            "documents/My Clippings.txt",
        ] {
            assert!(
                folder.path().join(path).is_file(),
                "{} lacks {path}",
                band.name()
            );
        }
        assert_eq!(
            folder.path().join("system").exists(),
            band.shows_system(),
            "{}",
            band.name()
        );
        for hidden in band.hidden() {
            assert!(
                !folder.path().join(hidden).exists(),
                "{} shows {hidden}",
                band.name()
            );
        }
    }
}

#[test]
fn the_tolino_device_holds_its_signs_and_a_book() {
    let folder = tempfile::tempdir().unwrap();
    write_device(Band::TolinoA4, folder.path()).unwrap();
    assert!(folder.path().join(".tolino").is_dir());
    assert!(folder.path().join(TOLINO_BOOK).is_file());
    let xml =
        std::fs::read_to_string(folder.path().join(".adobe-digital-editions/device.xml")).unwrap();
    assert!(xml.contains("value=\"16.2.2\""));
}

#[test]
fn a_folder_that_holds_a_device_takes_no_second_one() {
    let folder = tempfile::tempdir().unwrap();
    write_device(Band::Kindle5_16_6, folder.path()).unwrap();
    for band in [Band::Kindle5_17_1, Band::TolinoA4] {
        let error = write_device(band, folder.path()).unwrap_err();
        assert_eq!(error.kind(), std::io::ErrorKind::AlreadyExists, "{error}");
    }
    let version = std::fs::read_to_string(folder.path().join("system/version.txt")).unwrap();
    assert!(version.contains("5.16.6"), "{version}");
    assert!(!folder.path().join(".tolino").exists());
}
