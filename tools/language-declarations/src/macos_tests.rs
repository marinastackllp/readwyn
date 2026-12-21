use super::*;
use crate::tests::fixture;

const PLIST: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>
<plist version=\"1.0\">
<dict>
\t<key>CFBundleDevelopmentRegion</key>
\t<string>en</string>
\t<key>CFBundleName</key>
\t<string>Old</string>
\t<key>CFBundleDisplayName</key>
\t<string>Old</string>
\t<key>NSLocalNetworkUsageDescription</key>
\t<string>Old</string>
\t<key>NSExtension</key>
\t<dict>
\t\t<key>Inner</key>
\t\t<string>x</string>
\t</dict>
</dict>
</plist>
";

#[test]
fn the_info_plist_lists_each_language_and_takes_the_english_text() {
    let bundle = declare(PLIST, &APP_KEYS, &fixture()).unwrap();
    let plist = &bundle.info_plist;
    let compact: String = plist.split_whitespace().collect();
    assert!(
        compact.contains(
            "<dict><key>CFBundleLocalizations</key><array><string>en</string>\
             <string>de</string><string>ta</string></array>"
        ),
        "{plist}"
    );
    assert!(compact.contains("<key>CFBundleName</key><string>Readwyn</string>"));
    assert!(compact.contains("<key>CFBundleDisplayName</key><string>Readwyn</string>"));
    assert!(compact.contains(
        "<key>NSLocalNetworkUsageDescription</key><string>Readwynreadsthelibrariesofyour"
    ));
    assert!(!plist.contains("Old"));
    assert!(compact.contains("<key>Inner</key><string>x</string>"));
}

#[test]
fn each_language_gets_an_lproj_folder_with_its_translated_keys() {
    let bundle = declare(PLIST, &APP_KEYS, &fixture()).unwrap();
    let folders: Vec<&str> = bundle.strings.iter().map(|(l, _)| l.as_str()).collect();
    assert_eq!(folders, ["en", "de", "ta"]);
    let en = &bundle.strings[0].1;
    assert!(en.contains("\"CFBundleName\" = \"Readwyn\";"), "{en}");
    assert!(en.contains("\"CFBundleDisplayName\" = \"Readwyn\";"));
    assert!(en.contains(
        "\"NSLocalNetworkUsageDescription\" = \"Readwyn reads the libraries of your other Macs.\";"
    ));
    // German and Tamil translate no key of the bundle: the system takes the English of
    // Info.plist, and the folder declares the language.
    for (_, text) in &bundle.strings[1..] {
        assert!(!text.contains(" = "), "{text}");
    }
}

#[test]
fn a_translated_key_goes_into_the_folder_of_its_language() {
    let ta: &[(&str, &str)] = &[("package.ftl", "package-local-network = இந்த \"வலை\" \\ இல்\n")];
    let catalog = Catalog::new(&[("en", crate::tests::EN), ("ta", ta)]).unwrap();
    let bundle = declare(PLIST, &APP_KEYS, &catalog).unwrap();
    let (language, text) = &bundle.strings[1];
    assert_eq!(language, "ta");
    assert!(
        text.contains("\"NSLocalNetworkUsageDescription\" = \"இந்த \\\"வலை\\\" \\\\ இல்\";"),
        "{text}"
    );
    assert!(!text.contains("CFBundleName"));
}

#[test]
fn a_plist_without_a_key_or_with_the_list_already_fails() {
    let without = PLIST.replace("NSLocalNetworkUsageDescription", "Other");
    assert!(declare(&without, &APP_KEYS, &fixture()).is_err());
    let twice = declare(PLIST, &APP_KEYS, &fixture()).unwrap().info_plist;
    assert!(declare(&twice, &APP_KEYS, &fixture()).is_err());
}

/// The Info.plist files of the repository have each key that the bundles translate.
#[test]
fn the_info_plists_of_the_repository_take_the_declarations() {
    let Some(root) = ryn_test_rules::tree::source_tree() else {
        return;
    };
    let catalog = Catalog::new(&crate::embedded()).unwrap();
    for (file, keys) in [
        ("macos/Info.plist", &APP_KEYS[..]),
        ("macos/preview/Info.plist", &PREVIEW_KEYS[..]),
    ] {
        let plist = std::fs::read_to_string(root.join(file)).expect(file);
        let bundle = declare(&plist, keys, &catalog).unwrap();
        assert!(
            bundle
                .info_plist
                .contains("<key>CFBundleLocalizations</key>")
        );
        assert_eq!(bundle.strings[0].0, "en");
    }
}
