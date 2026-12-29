use super::*;

fn sorted(names: &[&str]) -> Vec<String> {
    let mut names: Vec<String> = names.iter().map(|n| n.to_string()).collect();
    names.sort_by(|a, b| natural_cmp(a, b));
    names
}

#[test]
fn runs_of_digits_compare_as_numbers() {
    assert_eq!(
        sorted(&["page10.jpg", "page2.jpg", "page1.jpg", "page11.jpg"]),
        ["page1.jpg", "page2.jpg", "page10.jpg", "page11.jpg"]
    );
    assert_eq!(
        sorted(&["v2/p10.jpg", "v10/p1.jpg", "v2/p9.jpg"]),
        ["v2/p9.jpg", "v2/p10.jpg", "v10/p1.jpg"]
    );
    assert_eq!(
        natural_cmp("p99999999999999999999999", "p100000000000000000000000"),
        Ordering::Less
    );
}

#[test]
fn full_width_digits_compare_as_numbers() {
    assert_eq!(
        sorted(&["第１０話/001.jpg", "第２話/001.jpg", "第１話/001.jpg"]),
        ["第１話/001.jpg", "第２話/001.jpg", "第１０話/001.jpg"]
    );
    assert_eq!(
        sorted(&["第1０話.jpg", "第０２話.jpg", "第１1話.jpg", "第3話.jpg"]),
        ["第０２話.jpg", "第3話.jpg", "第1０話.jpg", "第１1話.jpg"]
    );
}

#[test]
fn the_case_does_not_matter() {
    assert_eq!(
        sorted(&["B.jpg", "a.jpg", "C.jpg"]),
        ["a.jpg", "B.jpg", "C.jpg"]
    );
    assert_eq!(natural_cmp("Page2.JPG", "page10.jpg"), Ordering::Less);
}

#[test]
fn leading_zeros_and_bytes_decide_a_tie() {
    assert_eq!(natural_cmp("p7.jpg", "p007.jpg"), Ordering::Less);
    assert_eq!(natural_cmp("p007.jpg", "p7.jpg"), Ordering::Greater);
    assert_eq!(natural_cmp("p07.jpg", "p8.jpg"), Ordering::Less);
    assert_eq!(natural_cmp("p007a.jpg", "p7b.jpg"), Ordering::Less);
    assert_eq!(natural_cmp("A.jpg", "a.jpg"), Ordering::Less);
    assert_eq!(natural_cmp("a.jpg", "a.jpg"), Ordering::Equal);
    assert_eq!(natural_cmp("p0.jpg", "p00.jpg"), Ordering::Less);
}

#[test]
fn a_shorter_name_comes_first() {
    assert_eq!(natural_cmp("page", "page1"), Ordering::Less);
    assert_eq!(natural_cmp("page.jpg", "page1.jpg"), Ordering::Less);
    assert_eq!(natural_cmp("", "a"), Ordering::Less);
}

#[test]
fn page_names_are_images_outside_junk_folders() {
    for name in [
        "p1.jpg",
        "P1.JPEG",
        "Issue 1/p2.png",
        "a.gif",
        "a.WebP",
        ".hidden/p1.jpg",
        "./...And Then/p1.jpg",
    ] {
        assert!(is_page_name(name), "{name}");
    }
    for name in [
        "ComicInfo.xml",
        "notes.txt",
        "info.nfo",
        "Thumbs.db",
        "._p1.jpg",
        "Issue 1/._p1.jpg",
        "__MACOSX/Issue 1/p1.jpg",
        ".thumbnails/p1.jpg",
        ".Trash-1000/files/p1.jpg",
        ".DS_Store/p1.jpg",
        "../p1.jpg",
        "p1.jpg.txt",
        "jpg",
    ] {
        assert!(!is_page_name(name), "{name}");
    }
}

#[test]
fn entry_names_lose_leading_slashes_and_drives_and_parent_parts_drop() {
    for (raw, name) in [
        ("p1.jpg", Some("p1.jpg")),
        ("Issue 1/p1.jpg", Some("Issue 1/p1.jpg")),
        ("/p1.jpg", Some("p1.jpg")),
        ("//abs/p1.jpg", Some("abs/p1.jpg")),
        ("\\\\p1.jpg", Some("p1.jpg")),
        ("./p1.jpg", Some("p1.jpg")),
        ("././a/p1.jpg", Some("a/p1.jpg")),
        ("C:/p1.jpg", Some("p1.jpg")),
        ("c:\\a\\p1.jpg", Some("a/p1.jpg")),
        ("C:p1.jpg", Some("p1.jpg")),
        (".\\a\\p1.jpg", Some("a/p1.jpg")),
        ("a/b\\c.jpg", Some("a/b/c.jpg")),
        ("..\\..\\zoo-up\\p03.jpg", None),
        ("../p1.jpg", None),
        ("a/../p1.jpg", None),
        ("a\\..\\p1.jpg", None),
        ("..", None),
        ("/", None),
        ("", None),
        ("..p1.jpg", Some("..p1.jpg")),
        ("a/b..c.jpg", Some("a/b..c.jpg")),
    ] {
        assert_eq!(normalize_entry_name(raw).as_deref(), name, "{raw}");
    }
}

#[test]
fn a_comic_info_is_known_by_its_name() {
    assert!(is_comic_info_name("comicinfo.XML"));
    assert!(is_comic_info_name("Issue/ComicInfo.xml"));
    assert!(!is_comic_info_name("__MACOSX/ComicInfo.xml"));
    assert!(!is_comic_info_name("MyComicInfo.xml"));
}

#[test]
fn the_comic_info_at_the_root_wins_then_the_first_in_natural_order() {
    for (names, best) in [
        (
            &["b/c/ComicInfo.xml", "z/ComicInfo.xml", "ComicInfo.xml"][..],
            Some(2),
        ),
        (
            &["a/c/ComicInfo.xml", "a10/ComicInfo.xml", "a2/ComicInfo.xml"],
            Some(2),
        ),
        (&["ComicInfo.xml", "ComicInfo.xml"], Some(0)),
        (&[], None),
    ] {
        assert_eq!(choose_comic_info(names), best, "{names:?}");
    }
    assert!(comic_info_before("a2/ComicInfo.xml", "a10/ComicInfo.xml"));
    assert!(!comic_info_before("a10/ComicInfo.xml", "a2/ComicInfo.xml"));
    assert!(!comic_info_before("ComicInfo.xml", "ComicInfo.xml"));
}
