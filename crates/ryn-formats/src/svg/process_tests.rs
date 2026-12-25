use super::*;

#[test]
fn the_bundle_of_macos_gives_its_helper() {
    let bundle = tempfile::tempdir().unwrap();
    let program = bundle.path().join("MacOS").join("readwyn");
    let helper = bundle.path().join("Helpers").join(HELPER);
    assert_eq!(helper_of(&program), None);
    std::fs::create_dir(bundle.path().join("Helpers")).unwrap();
    std::fs::write(&helper, b"").unwrap();
    assert_eq!(helper_of(&program), Some(helper));
}

#[test]
fn each_answer_passes_the_pipe() {
    let answers = [
        Ok((b"<svg/>".to_vec(), (3, 5))),
        Err(SvgRefusal::NotSvg),
        Err(SvgRefusal::TooLarge {
            width: 70_000,
            height: 2,
        }),
        Err(SvgRefusal::TooComplex),
        Err(SvgRefusal::NamesFiles),
        Err(SvgRefusal::NoFont),
    ];
    for answer in answers {
        let mut pipe = Vec::new();
        write_answer(&mut pipe, &answer).unwrap();
        assert_eq!(read_answer(&mut pipe.as_slice()).unwrap(), answer);
    }
}
