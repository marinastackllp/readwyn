use super::*;

#[test]
fn the_toast_of_a_request_has_the_buttons_allow_and_deny() {
    let xml = toast_xml("Living room asks <to pair>", "Code “1234” & more", true);
    assert!(xml.contains("arguments=\"allow\""));
    assert!(xml.contains("arguments=\"deny\""));
    assert!(xml.contains("&lt;to pair&gt;"));
    assert!(xml.contains("&amp; more"));
    assert!(xml.find("allow").unwrap() < xml.find("deny").unwrap());
    let doc = XmlDocument::new().unwrap();
    doc.LoadXml(&HSTRING::from(xml)).unwrap();
}

#[test]
fn a_toast_without_a_request_has_no_buttons() {
    let xml = toast_xml("The icon is hidden", "Open Settings", false);
    assert!(!xml.contains("<actions>"));
}
