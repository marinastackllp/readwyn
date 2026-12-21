use super::*;

#[test]
fn the_app_is_in_the_folder_of_the_launcher() {
    assert_eq!(
        app_next_to(Path::new("/opt/readwyn/readwyn-cli.exe")),
        PathBuf::from("/opt/readwyn/readwyn.exe")
    );
    assert_eq!(
        app_next_to(Path::new("/opt/readwyn/readwyn-cli")),
        PathBuf::from("/opt/readwyn/readwyn")
    );
}

#[test]
fn the_command_puts_cli_before_the_arguments() {
    let args = ["books".into(), "--search".into(), "moby dick".into()];
    let command = command(Path::new("readwyn.exe"), args.into_iter());
    let given: Vec<_> = command.get_args().collect();
    assert_eq!(given, ["--cli", "books", "--search", "moby dick"]);
}
