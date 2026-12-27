use super::*;

#[test]
fn the_values_lose_their_line_end_and_must_be_one_word() {
    let access = Access::new("account-1\n", "secret-1\n").unwrap();
    assert_eq!(
        (access.account.as_str(), access.token.as_str()),
        ("account-1", "secret-1")
    );
    for (account, token) in [("", "t"), ("a", ""), ("a", "t\nHeader: x"), ("a b", "t")] {
        assert!(Access::new(account, token).is_err());
    }
}

#[cfg(unix)]
#[test]
fn the_access_comes_from_the_stack() {
    use std::os::unix::fs::PermissionsExt;
    let repo = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(repo.path().join("infrastructure/landing-page")).unwrap();
    let script = repo.path().join("infrastructure/pulumi");
    let write = |text: &str| {
        std::fs::write(&script, text).unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    };
    write(
        "#!/bin/sh\n[ \"$1 $2 $3 $4 $6 $7\" = \"-C infrastructure/landing-page config get --stack prod\" ] || exit 1\necho \"value-of-$5\"\n",
    );
    let access = of_the_stack(repo.path()).unwrap();
    assert_eq!(access.account, "value-of-accountId");
    assert_eq!(access.token, "value-of-cloudflare:apiToken");

    write("#!/bin/sh\necho 'no token in the keychain' >&2\nexit 1\n");
    let error = of_the_stack(repo.path()).err().unwrap();
    assert!(error.contains("no token in the keychain"), "{error}");
}
