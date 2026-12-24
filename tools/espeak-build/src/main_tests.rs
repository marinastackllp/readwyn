use super::*;

#[test]
fn the_program_of_a_package_has_the_licence_and_the_note_of_its_own_source() {
    for form in [
        &["linux", "x86_64"][..],
        &["linux", "aarch64"],
        &["windows"],
    ] {
        let tools = tempfile::tempdir().expect("dir");
        let base = tools.path().join("espeak");
        let root = base
            .join("src")
            .join(format!("espeak-ng-{}", espeak_build::VERSION));
        let out = base.join("out");
        std::fs::create_dir_all(root.join("src")).expect("source");
        std::fs::create_dir_all(&out).expect("out");
        std::fs::write(root.join("COPYING"), "the licence").expect("licence");
        for name in ["COPYING", "SOURCE.txt"] {
            std::fs::write(out.join(name), "of an older build").expect(name);
        }
        let mut args: Vec<String> = form.iter().map(|word| (*word).to_owned()).collect();
        args.push(tools.path().to_string_lossy().into_owned());

        let program = output(&args, |_, _| Ok(PathBuf::from("espeak-ng")));

        assert_eq!(program, Ok(PathBuf::from("espeak-ng")), "{form:?}");
        let read = |name: &str| std::fs::read_to_string(out.join(name)).expect(name);
        assert_eq!(read("SOURCE.txt"), espeak_build::source_note(), "{form:?}");
        assert_eq!(read("COPYING"), "the licence", "{form:?}");
    }
}
