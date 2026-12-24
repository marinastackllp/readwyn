use super::*;

fn sample() -> Package {
    Package {
        name: "Readwyn.Readwyn".into(),
        publisher: "CN=Readwyn Test".into(),
        version: "0.1.0.0".into(),
        description: "Your ebook library, reader & Kobo companion".into(),
        languages: vec!["en".into()],
    }
}

#[test]
fn the_manifest_is_xml_with_the_identity_and_the_extensions_of_the_app() {
    let text = appx_manifest(&sample());
    let doc = roxmltree::Document::parse(&text).unwrap();
    let identity = doc
        .descendants()
        .find(|n| n.has_tag_name("Identity"))
        .unwrap();
    assert_eq!(identity.attribute("Name"), Some("Readwyn.Readwyn"));
    assert_eq!(identity.attribute("Publisher"), Some("CN=Readwyn Test"));
    assert_eq!(identity.attribute("ProcessorArchitecture"), Some("x64"));
    let types: Vec<&str> = doc
        .descendants()
        .filter(|n| n.has_tag_name("FileType"))
        .filter_map(|n| n.text())
        .collect();
    assert_eq!(types, FILE_TYPES);
    let protocol = doc
        .descendants()
        .find(|n| n.has_tag_name("Protocol"))
        .unwrap();
    assert_eq!(protocol.attribute("Name"), Some("readwyn"));
    let task = doc
        .descendants()
        .find(|n| n.has_tag_name("StartupTask"))
        .unwrap();
    assert_eq!(task.attribute("TaskId"), Some(STARTUP_TASK));
    let capabilities: Vec<&str> = doc
        .descendants()
        .filter(|n| n.has_tag_name("Capability"))
        .filter_map(|n| n.attribute("Name"))
        .collect();
    assert_eq!(capabilities, ["runFullTrust", "unvirtualizedResources"]);
    assert!(text.contains("<desktop6:FileSystemWriteVirtualization>disabled<"));
    assert!(text.contains("reader &amp; Kobo"));
}

#[test]
fn the_firewall_lets_devices_and_reader_apps_in() {
    let text = appx_manifest(&sample());
    let doc = roxmltree::Document::parse(&text).unwrap();
    let open: Vec<std::ops::RangeInclusive<u16>> = doc
        .descendants()
        .filter(|n| n.has_tag_name("Rule"))
        .filter(|n| n.attribute("Direction") == Some("in"))
        .map(|n| {
            let port = |name| n.attribute(name).unwrap().parse().unwrap();
            port("LocalPortMin")..=port("LocalPortMax")
        })
        .collect();
    for port in [
        ryn_api::server::DEFAULT_PORT,
        ryn_api::opds::DEFAULT_OPDS_PORT,
    ] {
        assert!(open.iter().any(|range| range.contains(&port)), "{port}");
    }
}

#[test]
fn the_startup_task_starts_the_background_server() {
    let text = appx_manifest(&sample());
    let doc = roxmltree::Document::parse(&text).unwrap();
    let extension = doc
        .descendants()
        .find(|n| n.attribute("Category") == Some("windows.startupTask"))
        .unwrap();
    assert_eq!(
        extension.attribute((
            "http://schemas.microsoft.com/appx/manifest/uap/windows10/10",
            "Parameters"
        )),
        Some("--server")
    );
}

#[test]
fn the_alias_puts_the_command_line_program_on_the_path() {
    let text = appx_manifest(&sample());
    let doc = roxmltree::Document::parse(&text).unwrap();
    let extension = doc
        .descendants()
        .find(|n| n.attribute("Category") == Some("windows.appExecutionAlias"))
        .unwrap();
    assert_eq!(extension.attribute("Executable"), Some(crate::stage::CLI));
    let alias = extension
        .descendants()
        .find(|n| n.has_tag_name("ExecutionAlias"))
        .unwrap();
    assert_eq!(alias.attribute("Alias"), Some("readwyn-cli.exe"));
}

#[test]
fn a_cargo_version_gets_a_fourth_part_of_zero() {
    assert_eq!(package_version_with("0.1.0", 0).as_deref(), Some("0.1.0.0"));
    assert_eq!(
        package_version_with("1.12.3", 0).as_deref(),
        Some("1.12.3.0")
    );
    assert_eq!(package_version_with("1.0.0-beta", 0), None);
    assert_eq!(package_version_with("1.0", 0), None);
    assert_eq!(package_version_with("70000.0.0", 0), None);
}

#[test]
fn a_revision_is_the_fourth_part_of_the_version() {
    assert_eq!(package_version_with("0.1.0", 0).as_deref(), Some("0.1.0.0"));
    assert_eq!(package_version_with("0.1.0", 2).as_deref(), Some("0.1.0.2"));
    assert_eq!(package_version_with("1.0.0-beta", 2), None);
}

#[test]
fn the_package_needs_the_visual_c_runtime_framework() {
    let text = appx_manifest(&sample());
    let doc = roxmltree::Document::parse(&text).unwrap();
    let dependency = doc
        .descendants()
        .find(|n| n.has_tag_name("PackageDependency"))
        .unwrap();
    assert_eq!(dependency.attribute("Name"), Some(VCLIBS.0));
    assert!(
        dependency
            .attribute("Publisher")
            .unwrap()
            .starts_with("CN=Microsoft Corporation,")
    );
}

#[test]
fn the_manifest_declares_each_language_of_the_app() {
    let mut package = sample();
    package.languages = vec!["en".into(), "de".into(), "pt-BR".into(), "zh-Hans".into()];
    let text = appx_manifest(&package);
    let doc = roxmltree::Document::parse(&text).unwrap();
    let languages: Vec<&str> = doc
        .descendants()
        .filter(|n| n.has_tag_name("Resource"))
        .filter_map(|n| n.attribute("Language"))
        .collect();
    assert_eq!(languages, ["en", "de", "pt-BR", "zh-Hans"]);
}

#[test]
fn the_package_opens_the_same_book_files_as_the_linux_app() {
    let mime = include_str!("../../../linux/app/com.readwyn.Readwyn.xml");
    let doc = roxmltree::Document::parse(mime).unwrap();
    let mut linux: Vec<&str> = doc
        .descendants()
        .filter_map(|n| n.attribute("pattern"))
        .map(|glob| glob.trim_start_matches('*'))
        .chain([".epub", ".pdf"])
        .collect();
    linux.sort_unstable();
    let mut windows = FILE_TYPES.to_vec();
    windows.sort_unstable();
    assert_eq!(windows, linux);
}
