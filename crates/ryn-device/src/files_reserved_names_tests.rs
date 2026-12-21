use super::*;

#[test]
fn a_reserved_name_of_windows_gets_a_mark_after_its_base() {
    assert_eq!(sanitize_component("CON"), "CON_");
    assert_eq!(sanitize_component("nul"), "nul_");
    assert_eq!(sanitize_component("Aux.epub"), "Aux_.epub");
    assert_eq!(sanitize_component("prn.tar.gz"), "prn_.tar.gz");
    assert_eq!(sanitize_component("COM1"), "COM1_");
    assert_eq!(sanitize_component("lpt9.txt"), "lpt9_.txt");
    assert_eq!(sanitize_component("COM¹"), "COM¹_");
    assert_eq!(sanitize_component("LPT³.kepub.epub"), "LPT³_.kepub.epub");
    assert_eq!(sanitize_component("CON .txt"), "CON_ .txt");
}

#[test]
fn a_name_that_only_looks_like_a_reserved_one_stays() {
    for name in [
        "CONSOLE",
        "Connie",
        "COM10",
        "LPT",
        "COM",
        "NULL.txt",
        "a.CON",
        "COM0x",
        "AUXILIARY",
    ] {
        assert_eq!(sanitize_component(name), name);
    }
}
