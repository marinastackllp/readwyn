use super::*;

#[core::prelude::v1::test]
fn an_empty_folder_shows_by_its_name_only() {
    let home = tempfile::tempdir().unwrap();
    let folder = home.path().join("My Books");
    fs::create_dir(&folder).unwrap();
    let pool = Pool::new(
        crate::conn::Endpoint::Tcp("127.0.0.1:0".into()),
        crate::conn::Identity {
            mac_id: "mac-a".into(),
            mac_name: "Mac A".into(),
        },
        None,
    );
    let message = upload_folder_with_empty(&pool, &folder, &[])
        .unwrap_err()
        .message;
    assert_eq!(message, "My Books is empty");
}
