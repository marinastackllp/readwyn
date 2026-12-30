//! `sevenz_rust2` reserves all the memory that a header asks for, so this module checks the header
//! first.

use std::io::{Cursor, Read, Seek, SeekFrom};

use ryn_parse::bytes::{le_u32, le_u64};
use sevenz_rust2::{Archive, Block, Coder, EncoderMethod, Password};

use super::archive::{malformed, read_failed, sevenz_failed};
use crate::FormatError;

/// For the dictionaries of one block, which decode at the same time. The largest preset of 7-Zip
/// has a dictionary of 256 MiB.
const MAX_DICTIONARY_BYTES: u64 = if cfg!(test) { 16 << 20 } else { 512 << 20 };

/// `sevenz_rust2` reserves about 100 bytes for each byte of a header that declares many files. A
/// comic needs about 160 bytes of header for each page.
const MAX_HEADER_BYTES: u64 = if cfg!(test) { 64 << 10 } else { 4 << 20 };

/// Each coder has buffers of its own beside its dictionary. `sevenz_rust2` has this limit only
/// for a block with a BCJ2 coder.
const MAX_CODERS: u64 = 32;

const SIGNATURE: &[u8] = b"7z\xBC\xAF\x27\x1C";

const START_LEN: usize = 32;

const HEADER: u8 = 0x01;
const MAIN_STREAMS: u8 = 0x04;
const ENCODED_HEADER: u8 = 0x17;
const END: u8 = 0x00;

pub(crate) fn open_archive<R: Read + Seek>(
    source: &mut R,
    file_len: u64,
    password: &Password,
) -> Result<Archive, FormatError> {
    check_header(source, file_len, password)?;
    let mut archive = read(source, password)?;
    check_blocks(&archive.blocks)?;
    files_with_a_stream_first(&mut archive);
    Ok(archive)
}

fn read<R: Read + Seek>(source: &mut R, password: &Password) -> Result<Archive, FormatError> {
    // Not UI text: an error of the reader of the file format, for developers.
    Archive::read(source, password).map_err(|e| sevenz_failed("the 7z archive does not open", e))
}

fn check_memory(needed: u64, limit: u64) -> Result<(), FormatError> {
    if needed <= limit {
        return Ok(());
    }
    Err(FormatError::Malformed(format!(
        // Not UI text: an error of the reader of the file format, for developers.
        "the 7z archive needs too much memory: {needed}, more than {limit}"
    )))
}

fn bytes_at<R: Read + Seek>(source: &mut R, at: u64, len: u64) -> Result<Vec<u8>, FormatError> {
    let mut bytes = Vec::new();
    source
        .seek(SeekFrom::Start(at))
        .and_then(|_| source.by_ref().take(len).read_to_end(&mut bytes))
        // Not UI text: an error of the reader of the file format, for developers.
        .map_err(|e| read_failed("the 7z archive does not open", e))?;
    Ok(bytes)
}

/// Refuses only a header that takes too much memory: `sevenz_rust2` finds every other fault.
fn check_header<R: Read + Seek>(
    source: &mut R,
    file_len: u64,
    password: &Password,
) -> Result<(), FormatError> {
    let start = bytes_at(source, 0, START_LEN as u64)?;
    let (Some(offset), Some(len)) = (le_u64(&start, 12), le_u64(&start, 20)) else {
        return Ok(());
    };
    if !start.starts_with(SIGNATURE) {
        return Ok(());
    }
    if start[8..].iter().all(|&byte| byte == 0) {
        // `sevenz_rust2` would try each byte of the last MiB as the start of a header.
        // Not UI text: an error of the reader of the file format, for developers.
        return Err(malformed("the 7z archive does not open", "no start header"));
    }
    let Some(at) = offset
        .checked_add(START_LEN as u64)
        .filter(|&at| at <= file_len)
    else {
        return Ok(());
    };
    check_memory(len, MAX_HEADER_BYTES)?;
    let header = bytes_at(source, at, len)?;
    let Some((&ENCODED_HEADER, streams)) = header.split_first() else {
        return Ok(());
    };
    // The description of a compressed header has the form of the streams of a plain header.
    let mut plain = vec![HEADER, MAIN_STREAMS];
    plain.extend(streams);
    plain.push(END);
    let encoded = read(&mut Cursor::new(file_of(&plain)), password)?;
    check_blocks(&encoded.blocks)?;
    encoded
        .blocks
        .iter()
        .try_for_each(|block| check_memory(block.get_unpack_size(), MAX_HEADER_BYTES))
}

fn file_of(header: &[u8]) -> Vec<u8> {
    let mut place = 0u64.to_le_bytes().to_vec();
    place.extend((header.len() as u64).to_le_bytes());
    place.extend(crc32(header).to_le_bytes());
    let mut file = SIGNATURE.to_vec();
    file.extend([0, 4]);
    file.extend(crc32(&place).to_le_bytes());
    file.extend(place);
    file.extend(header);
    file
}

fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = flate2::Crc::new();
    crc.update(bytes);
    crc.sum()
}

fn check_blocks(blocks: &[Block]) -> Result<(), FormatError> {
    for block in blocks {
        check_memory(block.coders.len() as u64, MAX_CODERS)?;
        let dictionaries = block
            .coders
            .iter()
            .map(dictionary_bytes)
            .fold(0, u64::saturating_add);
        // Each of the four inputs of a BCJ2 coder can name the same coder, and `sevenz_rust2` makes
        // a decoder for each.
        let decoders = block
            .coders
            .iter()
            .filter(|coder| coder.encoder_method_id() == EncoderMethod::ID_BCJ2)
            .fold(1u64, |decoders, _| decoders.saturating_mul(4));
        check_memory(dictionaries.saturating_mul(decoders), MAX_DICTIONARY_BYTES)?;
    }
    Ok(())
}

fn dictionary_bytes(coder: &Coder) -> u64 {
    let properties = coder.properties();
    match coder.encoder_method_id() {
        EncoderMethod::ID_LZMA => le_u32(properties, 1).map_or(0, u64::from),
        EncoderMethod::ID_LZMA2 => properties.first().map_or(0, |&bits| {
            let bits = u64::from(bits.min(40));
            (2 | (bits & 1)) << (bits / 2 + 11)
        }),
        _ => 0,
    }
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
