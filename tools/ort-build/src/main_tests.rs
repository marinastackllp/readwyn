use super::*;

fn download(folder: &Path, pack: &ryn_tts::catalog::Pack) {
    for file in pack.files {
        let path = folder.join(pack.id).join(file.name);
        std::fs::create_dir_all(path.parent().expect("a folder")).expect("folder");
        std::fs::write(path, b"").expect("file");
    }
}

#[test]
fn the_operators_need_the_models_of_each_voice() {
    let folder = tempfile::tempdir().expect("temporary folder");
    let (first, others) = ryn_tts::catalog::packs().split_first().expect("packs");
    download(folder.path(), first);
    let error = pack_models(folder.path()).expect_err("the other packs are missing");
    for pack in others {
        assert!(error.contains(pack.id), "{} is not in: {error}", pack.id);
    }

    for pack in others {
        download(folder.path(), pack);
    }
    let models = pack_models(folder.path()).expect("each pack is there");
    assert!(models.len() >= ryn_tts::catalog::packs().len());

    let mut files = first.files.iter().map(|f| f.name);
    let model = files.find(|name| name.ends_with(".onnx")).expect("a model");
    std::fs::remove_file(folder.path().join(first.id).join(model)).expect("remove");
    let error = pack_models(folder.path()).expect_err("a model is missing");
    assert!(error.contains(first.id), "{} is not in: {error}", first.id);
}
