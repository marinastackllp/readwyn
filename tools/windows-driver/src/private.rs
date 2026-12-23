use std::path::Path;

use ryn_test_rules::private;

use crate::incus::{Incus, Result};
use crate::{linux, repo, scratch, send};

const ARCHIVE: &str = "/work/readwyn-private.tar";

pub fn root() -> String {
    format!("{}/", private::WORK)
}

pub(crate) fn to_container(incus: &Incus, container: &str) -> Result<String> {
    let tree = repo();
    let folder = private::work_folder(&tree)?;
    if linux::bash(incus, container, &private::work_present_script(&folder))? == 0 {
        return Ok(folder);
    }
    let files = private::fetch(&tree)?;
    let archive = scratch()?.join(format!("private-{}.tar", std::process::id()));
    let sent = pack(&files, &archive).and_then(|()| incus.push(&archive, container, ARCHIVE));
    let _ = std::fs::remove_file(&archive);
    sent?;
    let code = linux::bash(incus, container, &unpack_script(&folder))?;
    if code != 0 {
        return Err(format!(
            "the unpack of the private files in {container} ended with {code}"
        ));
    }
    Ok(folder)
}

pub fn pack(files: &Path, archive: &Path) -> Result<()> {
    let name = |e: std::io::Error| format!("{}: {e}", archive.display());
    let file = std::fs::File::create(archive).map_err(name)?;
    let mut builder = tar::Builder::new(std::io::BufWriter::new(file));
    builder.follow_symlinks(false);
    builder.append_dir_all(".", files).map_err(name)?;
    builder.into_inner().map_err(name)?;
    Ok(())
}

pub fn unpack_script(folder: &str) -> String {
    format!(
        "set -e; rm -rf {folder}.partial; mkdir -p {folder}.partial; \
         tar -xf {ARCHIVE} -C {folder}.partial; rm -f {ARCHIVE}; {}",
        private::work_done_script(folder)
    )
}

pub(crate) fn files(incus: &Incus, container: &str, folder: &str) -> Result<Vec<String>> {
    let out = send::bash_output(incus, container, &format!("find {folder} -type f"))?;
    let files: Vec<String> = out
        .lines()
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect();
    if files.is_empty() {
        return Err(format!("{container} has no file in {folder}"));
    }
    Ok(files)
}

#[cfg(test)]
#[path = "private_tests.rs"]
mod tests;
