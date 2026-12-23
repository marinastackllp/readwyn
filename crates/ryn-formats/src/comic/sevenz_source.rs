use std::io::{Read, Seek};

use sevenz_rust2::{Archive, Password};

use super::archive::sevenz_failed;
use crate::FormatError;

pub(crate) fn open_archive<R: Read + Seek>(
    source: &mut R,
    password: &Password,
) -> Result<Archive, FormatError> {
    let mut archive = Archive::read(source, password)
        // Not UI text: an error of the reader of the file format, for developers.
        .map_err(|e| sevenz_failed("the 7z archive does not open", e))?;
    files_with_a_stream_first(&mut archive);
    Ok(archive)
}

/// `BlockDecoder` takes as many files from the first file of a block as the block has streams. A
/// folder or an empty file between them would hide the last ones.
fn files_with_a_stream_first(archive: &mut Archive) {
    let blocks = std::mem::take(&mut archive.stream_map.file_block_index);
    let (with_stream, empty): (Vec<_>, Vec<_>) = std::mem::take(&mut archive.files)
        .into_iter()
        .zip(blocks)
        .partition(|(file, _)| file.has_stream);
    for (index, (_, block)) in with_stream.iter().enumerate().rev() {
        if let Some(block) = *block {
            archive.stream_map.block_first_file_index[block] = index;
        }
    }
    let empty = empty.into_iter().map(|(file, _)| (file, None));
    (archive.files, archive.stream_map.file_block_index) =
        with_stream.into_iter().chain(empty).unzip();
}
