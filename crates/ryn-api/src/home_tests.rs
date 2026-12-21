use super::*;

#[test]
fn the_passwd_home_is_an_absolute_folder() {
    let home = passwd_home().expect("a passwd entry");
    let home = std::path::Path::new(&home);
    assert!(home.is_absolute(), "{}", home.display());
}
