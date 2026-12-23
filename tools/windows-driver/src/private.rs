//! The private files of Readwyn for the Windows runs
//! (`docs/information/process.md`, "Data, processes, and secrets"): the test books and
//! the files of other people that some tests read. The tree does not hold them. A test
//! run brings the files of the commit of the tree to the work container
//! ([`to_container`]), at the path that `tools/readwyn-linux box sync` uses, and from
//! there to the same path on `C:` of the Windows VM ([`files`]). The test binaries get
//! the folder in the variable `READWYN_PRIVATE`.

use std::path::Path;

use ryn_test_rules::private;

use crate::incus::{Incus, Result};
use crate::{linux, repo, scratch, send};

/// The archive of the private files in the container, until the container unpacks it.
const ARCHIVE: &str = "/work/readwyn-private.tar";

/// The root of the private files in the container, as a folder of [`send::send`] whose
/// whole content the copy gives: the VM then keeps only the files of one commit.
pub fn root() -> String {
    format!("{}/", private::WORK)
}

/// Brings the private files of the tree to the container, if the container does not hold
/// the files of that commit. The files come from the store of this machine:
/// `ryn_test_rules::private::fetch` brings them there first, if they are missing. Returns
/// the folder of the files in the container.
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

/// Writes the content of the folder `files` to the tar file `archive`.
pub fn pack(files: &Path, archive: &Path) -> Result<()> {
    let name = |e: std::io::Error| format!("{}: {e}", archive.display());
    let file = std::fs::File::create(archive).map_err(name)?;
    let mut builder = tar::Builder::new(std::io::BufWriter::new(file));
    builder.follow_symlinks(false);
    builder.append_dir_all(".", files).map_err(name)?;
    builder.into_inner().map_err(name)?;
    Ok(())
}

/// The bash script that unpacks [`ARCHIVE`] to `folder`. The folder gets its name only when
/// it is whole (`private::work_done_script`).
pub fn unpack_script(folder: &str) -> String {
    format!(
        "set -e; rm -rf {folder}.partial; mkdir -p {folder}.partial; \
         tar -xf {ARCHIVE} -C {folder}.partial; rm -f {ARCHIVE}; {}",
        private::work_done_script(folder)
    )
}

/// The files of `folder` of the container, for the copy into the VM.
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
