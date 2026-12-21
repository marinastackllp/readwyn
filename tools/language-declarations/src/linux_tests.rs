use super::*;
use crate::tests::fixture;

#[test]
fn a_line_of_the_menu_entry_gets_a_key_for_each_translation() {
    let template =
        "[Desktop Entry]\nName=@package-name@\nComment=@package-summary@\nExec=readwyn %U\n";
    let out = expand(template, Kind::Desktop, &fixture()).unwrap();
    assert_eq!(
        out,
        "[Desktop Entry]\nName=Readwyn\nComment=Your ebook library, reader and Kobo companion\n\
         Comment[ta]=உங்கள் மின்னூல் நூலகம்\nExec=readwyn %U\n"
    );
}

#[test]
fn a_line_of_the_metadata_gets_a_copy_with_xml_lang_for_each_translation() {
    let template = "<component>\n  <summary>@package-summary@</summary>\n  <p>@package-description@</p>\n</component>\n";
    let out = expand(template, Kind::Metainfo, &fixture()).unwrap();
    assert_eq!(
        out,
        "<component>\n  <summary>Your ebook library, reader and Kobo companion</summary>\n  \
         <summary xml:lang=\"ta\">உங்கள் மின்னூல் நூலகம்</summary>\n  \
         <p>Readwyn keeps your books.</p>\n</component>\n"
    );
}

#[test]
fn a_text_is_escaped_for_its_file() {
    let ta: &[(&str, &str)] = &[("package.ftl", "package-summary = A & B < C\n    and \\ D\n")];
    let catalog = Catalog::new(&[("en", crate::tests::EN), ("ta", ta)]).unwrap();
    let desktop = expand("Comment=@package-summary@\n", Kind::Desktop, &catalog).unwrap();
    assert!(
        desktop.contains("Comment[ta]=A & B < C\\nand \\\\ D\n"),
        "{desktop}"
    );
    let xml = expand(
        "<summary>@package-summary@</summary>\n",
        Kind::Metainfo,
        &catalog,
    )
    .unwrap();
    assert!(
        xml.contains("<summary xml:lang=\"ta\">A &amp; B &lt; C\nand \\ D</summary>"),
        "{xml}"
    );
}

#[test]
fn a_placeholder_of_a_message_that_is_not_declared_fails() {
    assert!(expand("Name=@about-title@\n", Kind::Desktop, &fixture()).is_err());
    assert!(expand("<name>@package-name</name>\n", Kind::Metainfo, &fixture()).is_ok());
    assert!(expand("Name=x @package-name@\n", Kind::Desktop, &fixture()).is_err());
}

#[test]
fn a_folder_gives_the_locales_that_choose_it() {
    assert_eq!(locales("ta"), ["ta"]);
    assert_eq!(locales("zh-Hans"), ["zh_CN", "zh_SG"]);
    assert_eq!(locales("zh-Hant"), ["zh_TW", "zh_HK", "zh_MO"]);
    assert_eq!(locales("pt-BR"), ["pt"]);
    // The app chooses the folder for each of its locales (`ryn_text::language_of_system`).
    for folder in [
        "ta", "de", "fr", "es", "ja", "zh-Hans", "zh-Hant", "nl", "it", "pt-BR", "ko", "pl",
    ] {
        for locale in locales(folder) {
            assert_eq!(
                ryn_text::language_of_system(&[&locale], &[folder]),
                Some(folder),
                "{locale}"
            );
        }
    }
    // Portuguese of Portugal gets the translation of Brazil, as in the app.
    assert_eq!(
        ryn_text::language_of_system(&["pt_PT.UTF-8"], &["pt-BR"]),
        Some("pt-BR")
    );
}

#[test]
fn a_chinese_folder_gives_one_key_for_each_of_its_locales() {
    let zh: &[(&str, &str)] = &[("package.ftl", "package-summary = 电子书\n")];
    let catalog = Catalog::new(&[("en", crate::tests::EN), ("zh-Hans", zh)]).unwrap();
    let out = expand("Comment=@package-summary@\n", Kind::Desktop, &catalog).unwrap();
    assert!(
        out.contains("Comment[zh_CN]=电子书\nComment[zh_SG]=电子书\n"),
        "{out}"
    );
}

/// The menu entry and the metadata of the repository give their English text, and each
/// line that names the app comes from `locales/`.
#[test]
fn the_menu_entry_and_the_metadata_of_the_repository_expand() {
    let Some(repo) = ryn_test_rules::tree::source_tree() else {
        return;
    };
    let root = repo.join("linux/app");
    let desktop =
        std::fs::read_to_string(root.join("com.readwyn.Readwyn.desktop")).expect("the menu entry");
    let catalog = Catalog::new(&crate::embedded()).unwrap();
    let out = expand(&desktop, Kind::Desktop, &catalog).unwrap();
    for line in [
        "Name=Readwyn\n",
        "GenericName=Ebook library\n",
        "Comment=Your ebook library, reader and Kobo companion\n",
        "Keywords=ebook;epub;kobo;calibre;reader;library;\n",
    ] {
        assert!(out.contains(line), "{line}");
    }
    assert!(!out.contains('@'));
    let metainfo = std::fs::read_to_string(root.join("com.readwyn.Readwyn.metainfo.xml")).unwrap();
    let out = expand(&metainfo, Kind::Metainfo, &catalog).unwrap();
    assert!(out.contains("<name>Readwyn</name>"));
    assert!(out.contains("<summary>Your ebook library, reader and Kobo companion</summary>"));
    assert!(out.contains("<p>Readwyn keeps your books, your highlights and your Kobo"));
    assert!(!out.contains('@'));
}
