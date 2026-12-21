use super::*;

#[test]
fn each_tab_has_the_name_and_the_icon_of_the_design() {
    assert_eq!(
        Tab::ALL.map(Tab::label),
        [
            "Appearance",
            "Language",
            "Reading",
            "Accessibility",
            "Libraries",
            "3D library",
            "E-readers",
            "Reading services",
            "Other devices"
        ]
    );
    assert_eq!(tab_icon(Tab::Library3d), Icon::Hall);
    assert_eq!(tab_icon(Tab::Appearance), Icon::Appearance);
    assert_eq!(tab_icon(Tab::Language), Icon::Language);
    assert_eq!(tab_icon(Tab::Reading), Icon::Reading);
    assert_eq!(tab_icon(Tab::Accessibility), Icon::Accessibility);
    assert_eq!(tab_icon(Tab::Libraries), Icon::Library);
    assert_eq!(tab_icon(Tab::Ereaders), Icon::Ereader);
    assert_eq!(tab_icon(Tab::Services), Icon::Sync);
    assert_eq!(tab_icon(Tab::Devices), Icon::Display);
}

#[test]
fn a_device_icon_follows_its_name() {
    assert_eq!(device_icon("Sid’s MacBook Air"), Icon::Laptop);
    assert_eq!(device_icon("Old MacBook Pro"), Icon::Laptop);
    assert_eq!(device_icon("Studio Mac mini"), Icon::MacMini);
    assert_eq!(device_icon("Living room iMac"), Icon::Display);
    assert_eq!(device_icon("Kitchen"), Icon::Mac);
}
