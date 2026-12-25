//! The standard security handler of ISO 32000, with the empty user password only.

use std::collections::HashMap;

use aes::cipher::block_padding::NoPadding;
use aes::cipher::{
    BlockCipher, BlockDecrypt, BlockDecryptMut, BlockEncryptMut, KeyInit, KeyIvInit,
};
use aes::{Aes128, Aes256};
use md5::Md5;
use sha2::{Digest, Sha256, Sha384, Sha512};

use super::document::Document;
use super::object::{Dict, Object, Stream};
use crate::{FormatError, Protection};

const BLOCK: usize = 16;
/// ISO 32000 fills a shorter password with these bytes, so they are the whole empty password.
const EMPTY_PASSWORD: [u8; 32] = [
    0x28, 0xBF, 0x4E, 0x5E, 0x4E, 0x75, 0x8A, 0x41, 0x64, 0x00, 0x4E, 0x56, 0xFF, 0xFA, 0x01, 0x08,
    0x2E, 0x2E, 0x00, 0xB6, 0xD0, 0x68, 0x3E, 0x80, 0x2F, 0x0C, 0xA9, 0xFE, 0x64, 0x53, 0x69, 0x7A,
];

// Not UI text: an error of the reader of the file format, for developers.
const NEEDS_PASSWORD: &str = "a PDF that needs a password";
// Not UI text: an error of the reader of the file format, for developers.
const OTHER_PROTECTION: &str = "a PDF with another protection than a password";

pub(super) fn protection_of(error: &FormatError) -> Option<Protection> {
    match error {
        FormatError::Unsupported(message) if message == NEEDS_PASSWORD => {
            Some(Protection::Password)
        }
        FormatError::Unsupported(message) if message == OTHER_PROTECTION => Some(Protection::Drm),
        _ => None,
    }
}

fn other_protection() -> FormatError {
    FormatError::Unsupported(OTHER_PROTECTION.to_owned())
}

fn malformed(key: &[u8]) -> FormatError {
    FormatError::Malformed(format!(
        // Not UI text: an error of the reader of the file format, for developers.
        "the PDF encryption has no valid {}",
        String::from_utf8_lossy(key)
    ))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Method {
    Identity,
    Rc4,
    Aes128,
    Aes256,
}

pub(super) struct Decryption {
    key: Vec<u8>,
    strings: Method,
    streams: Method,
    filters: HashMap<Vec<u8>, Method>,
    encrypted_metadata: bool,
}

struct Entries<'d> {
    document: &'d Document,
    dict: &'d Dict,
    revision: i64,
    encrypted_metadata: bool,
}

impl<'d> Entries<'d> {
    fn bytes(&self, key: &[u8], length: usize) -> Result<&'d [u8], FormatError> {
        self.document
            .get(self.dict, key)
            .and_then(Object::as_bytes)
            .and_then(|bytes| bytes.get(..length))
            .ok_or_else(|| malformed(key))
    }

    fn int(&self, key: &[u8]) -> Result<i64, FormatError> {
        self.document
            .get(self.dict, key)
            .and_then(Object::as_int)
            .ok_or_else(|| malformed(key))
    }

    /// `None` if the file needs a password.
    fn key_before_aes_256(
        &self,
        file_id: &[u8],
        length: usize,
    ) -> Result<Option<Vec<u8>>, FormatError> {
        let owner = self.bytes(b"O", 32)?;
        // Some writers give the 32 bits as a positive number.
        let permissions = self.int(b"P")? as u32;
        let mut input = [
            &EMPTY_PASSWORD[..],
            owner,
            &permissions.to_le_bytes(),
            file_id,
        ]
        .concat();
        if self.revision >= 4 && !self.encrypted_metadata {
            input.extend_from_slice(&[0xFF; 4]);
        }
        let mut key = Md5::digest(input).to_vec();
        key.truncate(length);
        if self.revision == 2 {
            let mut check = EMPTY_PASSWORD;
            rc4(&key, &mut check);
            return Ok((check == self.bytes(b"U", 32)?).then_some(key));
        }
        for _ in 0..50 {
            key = Md5::digest(&key).to_vec();
            key.truncate(length);
        }
        let mut check = Md5::digest([&EMPTY_PASSWORD[..], file_id].concat());
        for round in 0..20 {
            let key: Vec<u8> = key.iter().map(|byte| byte ^ round).collect();
            rc4(&key, &mut check);
        }
        Ok((check[..] == *self.bytes(b"U", 16)?).then_some(key))
    }

    /// `None` if the file needs a password.
    fn aes_256_key(&self) -> Result<Option<Vec<u8>>, FormatError> {
        let (check, salts) = self.bytes(b"U", 48)?.split_at(32);
        let (check_salt, key_salt) = salts.split_at(8);
        if self.hash(check_salt) != check {
            return Ok(None);
        }
        let mut key = self.bytes(b"UE", 32)?.to_vec();
        cbc_decrypt::<Aes256>(&self.hash(key_salt), &[0; BLOCK], &mut key);
        Ok(Some(key))
    }

    fn hash(&self, salt: &[u8]) -> Vec<u8> {
        let mut key = Sha256::digest(salt).to_vec();
        if self.revision == 5 {
            return key;
        }
        let mut round = 0;
        loop {
            let mut data = key.repeat(64);
            let length = data.len();
            let (cipher_key, iv) = key[..2 * BLOCK].split_at(BLOCK);
            let last = cbc::Encryptor::<Aes128>::new_from_slices(cipher_key, iv)
                .ok()
                .and_then(|cipher| {
                    cipher
                        .encrypt_padded_mut::<NoPadding>(&mut data, length)
                        .ok()
                })
                .and_then(|data| data.last().copied())
                .unwrap_or(0);
            // 256 % 3 is 1, so the sum of the bytes has the remainder of the number that they write.
            let sum: u32 = data[..BLOCK].iter().map(|byte| u32::from(*byte)).sum();
            key = match sum % 3 {
                0 => Sha256::digest(&data).to_vec(),
                1 => Sha384::digest(&data).to_vec(),
                _ => Sha512::digest(&data).to_vec(),
            };
            round += 1;
            if round >= 64 && i32::from(last) <= round - 32 {
                key.truncate(32);
                return key;
            }
        }
    }
}

impl Decryption {
    pub(super) fn new(
        document: &Document,
        dict: &Dict,
        file_id: &[u8],
    ) -> Result<Decryption, FormatError> {
        let name = |dict, key| document.get(dict, key).and_then(Object::as_name);
        if name(dict, b"Filter").ok_or_else(|| malformed(b"Filter"))? != b"Standard" {
            return Err(other_protection());
        }
        let mut entries = Entries {
            document,
            dict,
            revision: 0,
            encrypted_metadata: document.get(dict, b"EncryptMetadata")
                != Some(&Object::Bool(false)),
        };
        entries.revision = entries.int(b"R")?;
        let version = entries.int(b"V")?;
        let declared = usize::try_from(entries.int(b"Length").unwrap_or(40) / 8)
            .unwrap_or(0)
            .clamp(5, 16);
        let key = match (version, entries.revision) {
            (1, 2..=4) => entries.key_before_aes_256(file_id, 5)?,
            (2, 2..=4) => entries.key_before_aes_256(file_id, declared)?,
            // Some files of version 4 have a wrong `Length` or none: their key has 16 bytes.
            (4, 2..=4) => match entries.key_before_aes_256(file_id, 16)? {
                None => entries.key_before_aes_256(file_id, declared)?,
                key => key,
            },
            (5, 5 | 6) => entries.aes_256_key()?,
            _ => return Err(other_protection()),
        };
        let key = key.ok_or_else(|| FormatError::Unsupported(NEEDS_PASSWORD.to_owned()))?;

        let mut filters = HashMap::from([(b"Identity".to_vec(), Method::Identity)]);
        let (mut strings, mut streams) = (Method::Rc4, Method::Rc4);
        if version >= 4 {
            let methods = document.get(dict, b"CF").and_then(Object::as_dict);
            for (filter, value) in methods.iter().flat_map(|methods| &methods.0) {
                let method = document
                    .resolve(value)
                    .as_dict()
                    .and_then(|filter| name(filter, b"CFM"));
                let method = match method {
                    Some(b"V2") if version == 4 => Method::Rc4,
                    Some(b"AESV2") if version == 4 => Method::Aes128,
                    Some(b"AESV3") if version == 5 => Method::Aes256,
                    _ => continue,
                };
                filters.entry(filter.clone()).or_insert(method);
            }
            let method = |key| {
                let filter = name(dict, key).unwrap_or(b"Identity");
                filters.get(filter).copied().ok_or_else(other_protection)
            };
            (strings, streams) = (method(b"StrF")?, method(b"StmF")?);
        }
        Ok(Decryption {
            key,
            strings,
            streams,
            filters,
            encrypted_metadata: entries.encrypted_metadata,
        })
    }

    /// `cut_end` gives the end of line before `endstream`: the scan of the file cuts it off, also if
    /// it is the end of the encrypted data.
    pub(super) fn object<'f>(
        &self,
        id: u32,
        generation: u16,
        object: &mut Object,
        cut_end: impl FnOnce() -> &'f [u8],
    ) {
        if let Object::Stream(stream) = object {
            if stream.dict.get(b"Type").and_then(Object::as_name) == Some(b"XRef") {
                return;
            }
            let method = self.method_of(&stream.dict);
            let missing = stream.data.len().next_multiple_of(BLOCK) - stream.data.len();
            if matches!(method, Method::Aes128 | Method::Aes256) && matches!(missing, 1 | 2) {
                stream
                    .data
                    .extend_from_slice(cut_end().get(..missing).unwrap_or_default());
            }
            decrypt(
                method,
                &self.object_key(method, id, generation),
                &mut stream.data,
            );
        }
        let key = self.object_key(self.strings, id, generation);
        decrypt_strings(self.strings, &key, object);
    }

    fn object_key(&self, method: Method, id: u32, generation: u16) -> Vec<u8> {
        if matches!(method, Method::Identity | Method::Aes256) {
            return self.key.clone();
        }
        let mut input = self.key.clone();
        input.extend_from_slice(&id.to_le_bytes()[..3]);
        input.extend_from_slice(&generation.to_le_bytes());
        if method == Method::Aes128 {
            input.extend_from_slice(b"sAlT");
        }
        let mut key = Md5::digest(input).to_vec();
        key.truncate(self.key.len() + 5);
        key
    }

    fn method_of(&self, stream: &Dict) -> Method {
        let first = |key| match stream.get(key) {
            Some(Object::Array(items)) => items.first(),
            other => other,
        };
        if first(b"Filter").and_then(Object::as_name) == Some(b"Crypt") {
            return first(b"DecodeParms")
                .and_then(Object::as_dict)
                .and_then(|params| params.get(b"Name"))
                .and_then(Object::as_name)
                .and_then(|name| self.filters.get(name))
                .copied()
                .unwrap_or(Method::Identity);
        }
        let is_metadata = stream.get(b"Type").and_then(Object::as_name) == Some(b"Metadata");
        if is_metadata && !self.encrypted_metadata {
            return Method::Identity;
        }
        self.streams
    }
}

fn decrypt_strings(method: Method, key: &[u8], object: &mut Object) {
    match object {
        Object::String(bytes) => decrypt(method, key, bytes),
        Object::Array(items) => {
            for item in items {
                decrypt_strings(method, key, item);
            }
        }
        Object::Dict(dict) | Object::Stream(Stream { dict, .. }) => {
            for (_, value) in &mut dict.0 {
                decrypt_strings(method, key, value);
            }
        }
        _ => {}
    }
}

fn decrypt(method: Method, key: &[u8], data: &mut Vec<u8>) {
    match method {
        Method::Identity => {}
        Method::Rc4 => rc4(key, data),
        Method::Aes128 => aes_decrypt::<Aes128>(key, data),
        Method::Aes256 => aes_decrypt::<Aes256>(key, data),
    }
}

fn rc4(key: &[u8], data: &mut [u8]) {
    if key.is_empty() || data.is_empty() {
        return;
    }
    let mut state: [u8; 256] = std::array::from_fn(|i| i as u8);
    let mut j = 0u8;
    for i in 0..state.len() {
        j = j.wrapping_add(state[i]).wrapping_add(key[i % key.len()]);
        state.swap(i, usize::from(j));
    }
    let (mut i, mut j) = (0u8, 0u8);
    for byte in data {
        i = i.wrapping_add(1);
        j = j.wrapping_add(state[usize::from(i)]);
        state.swap(usize::from(i), usize::from(j));
        let sum = state[usize::from(i)].wrapping_add(state[usize::from(j)]);
        *byte ^= state[usize::from(sum)];
    }
}

fn aes_decrypt<C>(key: &[u8], data: &mut Vec<u8>)
where
    C: BlockCipher + BlockDecrypt + KeyInit,
{
    let Some((iv, blocks)) = data.split_first_chunk_mut::<BLOCK>() else {
        return;
    };
    let length = blocks.len() / BLOCK * BLOCK;
    if length == 0 {
        return;
    }
    cbc_decrypt::<C>(key, iv, &mut blocks[..length]);
    data.copy_within(BLOCK..BLOCK + length, 0);
    let padding = match data[length - 1] {
        padding @ 1..=16 => usize::from(padding),
        _ => 0,
    };
    data.truncate(length - padding);
}

/// `data` must be whole blocks.
fn cbc_decrypt<C>(key: &[u8], iv: &[u8; BLOCK], data: &mut [u8])
where
    C: BlockCipher + BlockDecrypt + KeyInit,
{
    if let Ok(cipher) = cbc::Decryptor::<C>::new_from_slices(key, iv) {
        let _ = cipher.decrypt_padded_mut::<NoPadding>(data);
    }
}
