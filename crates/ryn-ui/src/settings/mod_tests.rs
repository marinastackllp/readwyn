use gpui::AssetSource;

use super::*;
use crate::assets::Assets;

#[test]
fn each_tab_has_the_name_and_the_icon_of_the_design() {
    let board = include_str!("../../../../design/quire/LinuxSettings.dc.html");
    let mut rest = &board[board.find("class=\"pt").expect("the board has tabs")..];
    for tab in Tab::ALL {
        let name = tab.label();
        let (before, after) = rest
            .split_once(&format!("</svg>{name}<"))
            .unwrap_or_else(|| panic!("the board has no {name} after the tab before it"));
        let drawing = |svg: &str| {
            let (_, inside) = svg.rsplit_once("<svg").unwrap().1.split_once('>').unwrap();
            inside.replace("currentColor", "#000").replace("</svg>", "")
        };
        let icon = Assets.load(tab_icon(tab).path()).unwrap().unwrap();
        let icon = std::str::from_utf8(&icon).unwrap();
        assert_eq!(drawing(icon).trim(), drawing(before).trim(), "{name}");
        rest = after;
    }
    assert_eq!(rest.matches("class=\"pt").count(), 0, "a tab is missing");
}

#[test]
fn a_device_icon_follows_its_name() {
    assert_eq!(device_icon("Sid’s MacBook Air"), Icon::Laptop);
    assert_eq!(device_icon("Old MacBook Pro"), Icon::Laptop);
    assert_eq!(device_icon("Studio Mac mini"), Icon::MacMini);
    assert_eq!(device_icon("Living room iMac"), Icon::Display);
    assert_eq!(device_icon("Kitchen"), Icon::Mac);
}
