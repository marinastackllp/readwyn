use super::*;

#[test]
fn the_oeb_version_comes_from_the_doctype() {
    let opf = "<?xml version=\"1.0\"?>\n<!DOCTYPE package PUBLIC \"+//ISBN 0-9673008-1-9//DTD OEB 1.0.1 Package//EN\" \"http://openebook.org/dtds/oeb-1.0.1/oebpkg101.dtd\">";
    assert_eq!(oeb_version(opf).as_deref(), Some("1.0.1"));
    let opf = "<!DOCTYPE package PUBLIC \"+//ISBN 0-9673008-1-9//DTD OEB 1.2 Package//EN\" \"x\">";
    assert_eq!(oeb_version(opf).as_deref(), Some("1.2"));
    let opf = "<!DOCTYPE html PUBLIC \"+//ISBN 0-9673008-1-9//DTD OEB 1.2 Document//EN\" \"x\">";
    assert_eq!(oeb_version(opf), None);
    assert_eq!(oeb_version("<package version=\"2.0\">"), None);
}

#[test]
fn manifest_ids_become_valid_and_unique() {
    let mut used = UsedIds::default();
    assert_eq!(item_id("1", &mut used), "id-1");
    assert_eq!(item_id("a b", &mut used), "a_b");
    assert_eq!(item_id("a_b", &mut used), "a_b-1");
}

#[test]
fn the_converted_book_has_no_date_of_a_modification() {
    let dates = |dates: &str| -> Vec<String> {
        let opf = format!(r#"<package version="2.0"><metadata>{dates}</metadata></package>"#);
        let (metadata, _) = metadata(&xml::parse(&opf), b"");
        let dates = metadata.dc.into_iter().filter(|d| d.name == "date");
        dates.map(|d| d.value).collect()
    };
    let modified = r#"<dc:date opf:event="modification">2021-07-04</dc:date>"#;
    let published = r#"<dc:date opf:event="publication">1935-01-01</dc:date>"#;
    assert!(dates(modified).is_empty(), "{:?}", dates(modified));
    assert_eq!(dates(&format!("{modified}{published}")), ["1935-01-01"]);
}
