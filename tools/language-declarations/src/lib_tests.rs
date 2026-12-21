use super::*;

/// A fake `locales/`: English with every declared message, Tamil with one translated
/// message, and German without a declared message.
pub(crate) const EN: &[(&str, &str)] = &[
    ("shared.ftl", "-brand-name = Readwyn\n"),
    (
        "package.ftl",
        "package-name = { -brand-name }\n\
         package-generic-name = Ebook library\n\
         package-summary = Your ebook library, reader and Kobo companion\n\
         package-description = { -brand-name } keeps your books.\n\
         package-keywords = ebook;epub;\n\
         package-local-network = { -brand-name } reads the libraries of your other Macs.\n",
    ),
];
pub(crate) const TA: &[(&str, &str)] = &[("package.ftl", "package-summary = உங்கள் மின்னூல் நூலகம்\n")];
pub(crate) const DE: &[(&str, &str)] = &[("about.ftl", "about-title = Über Readwyn\n")];

pub(crate) fn fixture() -> Catalog {
    Catalog::new(&[("de", DE), ("en", EN), ("ta", TA)]).unwrap()
}

#[test]
fn the_languages_are_the_folders_with_english_first() {
    assert_eq!(fixture().languages(), ["en", "de", "ta"]);
}

#[test]
fn a_catalog_needs_english() {
    assert!(Catalog::new(&[("ta", TA)]).is_err());
}

#[test]
fn a_message_is_declared_in_english_and_in_each_language_whose_folder_has_it() {
    let catalog = fixture();
    let summary = catalog.translations("package-summary", "linux").unwrap();
    assert_eq!(
        summary,
        [
            (
                "en",
                "Your ebook library, reader and Kobo companion".to_owned()
            ),
            ("ta", "உங்கள் மின்னூல் நூலகம்".to_owned()),
        ]
    );
    let name = catalog.translations("package-name", "linux").unwrap();
    assert_eq!(name, [("en", "Readwyn".to_owned())]);
    assert!(catalog.translations("package-nothing", "linux").is_err());
}

#[test]
fn a_translation_that_does_not_format_is_left_out() {
    // The Tamil folder has no term -brand-name: the system takes the English text.
    let ta: &[(&str, &str)] = &[("package.ftl", "package-name = { -brand-name }\n")];
    let catalog = Catalog::new(&[("en", EN), ("ta", ta)]).unwrap();
    assert_eq!(
        catalog.translations("package-name", "mac").unwrap(),
        [("en", "Readwyn".to_owned())]
    );
}

/// The languages of the packages are the folders of `locales/` of the repository.
#[test]
fn the_languages_of_the_packages_are_the_folders_of_locales() {
    let Some(root) = ryn_test_rules::tree::source_tree() else {
        return;
    };
    let entries = std::fs::read_dir(root.join("locales")).expect("the folder locales/");
    let mut folders: Vec<String> = entries
        .filter_map(Result::ok)
        .filter(|e| e.path().is_dir())
        .filter_map(|e| e.file_name().to_str().map(str::to_owned))
        .collect();
    folders.sort();
    let catalog = Catalog::new(&embedded()).unwrap();
    let mut languages: Vec<String> = catalog
        .languages()
        .iter()
        .map(|l| (*l).to_owned())
        .collect();
    assert_eq!(languages.first().map(String::as_str), Some("en"));
    languages.sort();
    assert_eq!(languages, folders);
}

/// Each declared message is in `locales/en/` and needs no argument other than `system`,
/// on each system.
#[test]
fn each_declared_message_is_in_english_without_arguments() {
    let catalog = Catalog::new(&embedded()).unwrap();
    for id in MESSAGES {
        for system in ["mac", "linux", "windows"] {
            let texts = catalog.translations(id, system).unwrap();
            let (language, text) = &texts[0];
            assert_eq!(*language, "en");
            assert!(!text.is_empty() && text != id, "{id}: {text}");
        }
    }
}
