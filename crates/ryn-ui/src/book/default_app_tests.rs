use std::collections::HashMap;
use std::path::{Path, PathBuf};

use super::*;

/// A set of files of the system, by path.
struct Files(HashMap<PathBuf, String>);

impl Files {
    fn new(files: &[(&str, &str)]) -> Self {
        Files(
            files
                .iter()
                .map(|(path, text)| (PathBuf::from(path), (*text).to_owned()))
                .collect(),
        )
    }

    fn read(&self, path: &Path) -> Option<String> {
        self.0.get(path).cloned()
    }
}

/// The places of a desktop with the defaults of the XDG Base Directory specification.
fn dirs() -> Dirs {
    Dirs::from_vars(|name| match name {
        "HOME" => Some("/home/ann".to_owned()),
        "XDG_CURRENT_DESKTOP" => Some("ubuntu:GNOME".to_owned()),
        "LANG" => Some("de_DE.UTF-8".to_owned()),
        _ => None,
    })
}

const EVINCE: &str = "[Desktop Entry]\nType=Application\nName=Document Viewer\nName[de]=Dokumentenbetrachter\nExec=evince %U\n\n[Desktop Action new-window]\nName=New Window\n";
const FOLIATE: &str = "[Desktop Entry]\nType=Application\nName = Foliate\nExec=foliate %U\n";

#[test]
fn the_places_follow_the_xdg_variables_and_their_defaults() {
    let d = dirs();
    assert_eq!(
        d.config,
        vec![
            PathBuf::from("/home/ann/.config"),
            PathBuf::from("/etc/xdg")
        ]
    );
    assert_eq!(
        d.data,
        vec![
            PathBuf::from("/home/ann/.local/share"),
            PathBuf::from("/usr/local/share"),
            PathBuf::from("/usr/share"),
        ]
    );
    assert_eq!(d.desktops, vec!["ubuntu".to_owned(), "gnome".to_owned()]);
    assert_eq!(d.languages, vec!["de_DE".to_owned(), "de".to_owned()]);
    let set = Dirs::from_vars(|name| match name {
        "HOME" => Some("/home/ann".to_owned()),
        "XDG_CONFIG_HOME" => Some("/cfg".to_owned()),
        "XDG_DATA_DIRS" => Some("/opt/share::/usr/share".to_owned()),
        "LC_MESSAGES" => Some("sr_RS.UTF-8@latin".to_owned()),
        "LANG" => Some("en_GB.UTF-8".to_owned()),
        _ => None,
    });
    assert_eq!(set.config[0], PathBuf::from("/cfg"));
    assert_eq!(
        set.data,
        vec![
            PathBuf::from("/home/ann/.local/share"),
            PathBuf::from("/opt/share"),
            PathBuf::from("/usr/share"),
        ]
    );
    assert_eq!(
        set.languages,
        vec![
            "sr_RS@latin".to_owned(),
            "sr_RS".to_owned(),
            "sr@latin".to_owned(),
            "sr".to_owned()
        ]
    );
}

#[test]
fn each_book_type_of_the_menu_entry_has_its_mime_type() {
    // The types that `linux/app/com.readwyn.Readwyn.xml` gives to the globs.
    let xml = include_str!("../../../../linux/app/com.readwyn.Readwyn.xml");
    for part in xml.split("<mime-type type=\"").skip(1) {
        let name = part.split('"').next().unwrap_or_default();
        for glob in part.split("<glob pattern=\"*.").skip(1) {
            let extension = glob.split('"').next().unwrap_or_default();
            assert_eq!(mime_types(extension).first(), Some(&name), "{extension}");
        }
    }
    assert_eq!(mime_types("EPUB"), ["application/epub+zip"]);
    assert_eq!(mime_types("pdf"), ["application/pdf"]);
    assert!(mime_types("txt").is_empty());
}

#[test]
fn the_default_app_is_the_name_of_its_desktop_entry() {
    let files = Files::new(&[
        (
            "/home/ann/.config/mimeapps.list",
            "[Added Associations]\napplication/pdf=foliate.desktop;\n\n[Default Applications]\napplication/pdf=org.gnome.Evince.desktop;\n",
        ),
        ("/usr/share/applications/org.gnome.Evince.desktop", EVINCE),
    ]);
    let mut d = dirs();
    assert_eq!(
        default_app_name(&d, "pdf", &|p| files.read(p)),
        Some("Dokumentenbetrachter".to_owned())
    );
    d.languages.clear();
    assert_eq!(
        default_app_name(&d, "PDF", &|p| files.read(p)),
        Some("Document Viewer".to_owned())
    );
}

#[test]
fn the_first_list_with_an_installed_app_wins() {
    let files = Files::new(&[
        // The list of the desktop comes before the list of the user in the same place.
        (
            "/home/ann/.config/gnome-mimeapps.list",
            "[Default Applications]\napplication/epub+zip=missing.desktop;foliate.desktop;\n",
        ),
        (
            "/home/ann/.config/mimeapps.list",
            "[Default Applications]\napplication/epub+zip=org.gnome.Evince.desktop\n",
        ),
        (
            "/home/ann/.local/share/applications/foliate.desktop",
            FOLIATE,
        ),
        ("/usr/share/applications/org.gnome.Evince.desktop", EVINCE),
    ]);
    let d = dirs();
    assert_eq!(
        default_app_name(&d, "epub", &|p| files.read(p)),
        Some("Foliate".to_owned())
    );
}

#[test]
fn the_lists_of_the_system_and_the_old_defaults_list_count_too() {
    let files = Files::new(&[
        (
            "/usr/share/applications/defaults.list",
            "[Default Applications]\napplication/vnd.comicbook+zip=org.gnome.Evince.desktop\n",
        ),
        ("/usr/share/applications/org.gnome.Evince.desktop", EVINCE),
    ]);
    let mut d = dirs();
    d.languages.clear();
    assert_eq!(
        default_app_name(&d, "cbz", &|p| files.read(p)),
        Some("Document Viewer".to_owned())
    );
}

#[test]
fn an_alias_of_the_type_finds_the_default_app() {
    let files = Files::new(&[
        (
            "/home/ann/.config/mimeapps.list",
            "[Default Applications]\napplication/x-cbz=foliate.desktop\n",
        ),
        ("/usr/share/applications/foliate.desktop", FOLIATE),
    ]);
    assert_eq!(
        default_app_name(&dirs(), "cbz", &|p| files.read(p)),
        Some("Foliate".to_owned())
    );
}

#[test]
fn a_desktop_id_with_a_dash_can_name_a_subfolder() {
    let files = Files::new(&[
        (
            "/home/ann/.config/mimeapps.list",
            "[Default Applications]\napplication/pdf=kde4-okular.desktop\n",
        ),
        (
            "/usr/share/applications/kde4/okular.desktop",
            "[Desktop Entry]\nName=Okular\n",
        ),
    ]);
    assert_eq!(
        default_app_name(&dirs(), "pdf", &|p| files.read(p)),
        Some("Okular".to_owned())
    );
}

#[test]
fn without_a_default_or_an_installed_app_there_is_no_name() {
    // Only `[Default Applications]` names a default: an added association does not.
    let files = Files::new(&[
        (
            "/home/ann/.config/mimeapps.list",
            "[Added Associations]\napplication/pdf=foliate.desktop;\n\n[Default Applications]\napplication/epub+zip=gone.desktop\n",
        ),
        ("/usr/share/applications/foliate.desktop", FOLIATE),
        (
            "/usr/share/applications/hidden.desktop",
            "[Desktop Entry]\nName=Hidden\nHidden=true\n",
        ),
        (
            "/etc/xdg/mimeapps.list",
            "[Default Applications]\napplication/x-mobipocket-ebook=hidden.desktop\n",
        ),
    ]);
    let d = dirs();
    let read = |p: &Path| files.read(p);
    assert_eq!(default_app_name(&d, "pdf", &read), None);
    assert_eq!(default_app_name(&d, "epub", &read), None);
    assert_eq!(default_app_name(&d, "mobi", &read), None);
    assert_eq!(default_app_name(&d, "txt", &read), None);
}
