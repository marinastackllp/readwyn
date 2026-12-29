use super::*;
use std::io::Cursor;

fn one_page_cbz(dir: &Path) -> PathBuf {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    zip.start_file("p1.jpg", options).unwrap();
    zip.write_all(&image::tests::jpeg_header(10, 10, 0xC0, 0))
        .unwrap();
    let bytes = zip.finish().unwrap().into_inner();
    let path = dir.join("in.cbz");
    std::fs::write(&path, bytes).unwrap();
    path
}

fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

fn failed_sync(folder: &Path) -> std::io::Result<()> {
    assert!(folder.join("out.cbz").is_file(), "the sync comes first");
    Err(std::io::Error::other("a disk error"))
}

#[test]
fn a_copy_whose_folder_does_not_sync_after_the_rename_fails_with_the_io_error() {
    let dir = tempfile::tempdir().unwrap();
    let path = one_page_cbz(dir.path());
    let out = dir.path().join("out.cbz");
    let result = write_cbz_synced(&path, Format::Cbz, &out, &Limits::DEFAULT, failed_sync);
    assert!(matches!(result, Err(FormatError::Io(_))), "{result:?}");
    assert_eq!(names(dir.path()), ["in.cbz", "out.cbz"]);
}
