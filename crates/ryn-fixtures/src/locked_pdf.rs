//! PDF files that the standard security handler of ISO 32000 encrypts.

use aes::cipher::block_padding::{NoPadding, Pkcs7};
use aes::cipher::{BlockEncrypt, BlockEncryptMut, KeyInit, KeyIvInit};
use aes::{Aes128, Aes256};
use md5::Md5;
use sha2::{Digest, Sha256, Sha384, Sha512};

const PADDING: [u8; 32] = *b"\x28\xBF\x4E\x5E\x4E\x75\x8A\x41\x64\x00\x4E\x56\xFF\xFA\x01\x08\
\x2E\x2E\x00\xB6\xD0\x68\x3E\x80\x2F\x0C\xA9\xFE\x64\x53\x69\x7A";
const FILE_ID: [u8; 16] = *b"Readwyn fixture.";
/// The generation of an object is a part of its key.
const CONTENT: (u32, u8) = (6, 1);
const OWNER_PASSWORD: &[u8] = b"the owner";
/// No print, no copy, and no change.
const PERMISSIONS: i32 = -3904;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cipher {
    Rc4Revision2,
    Rc4Revision3,
    Rc4Revision4,
    Aes128,
    Aes256Revision5,
    Aes256Revision6,
}

impl Cipher {
    pub const ALL: [Cipher; 6] = [
        Cipher::Rc4Revision2,
        Cipher::Rc4Revision3,
        Cipher::Rc4Revision4,
        Cipher::Aes128,
        Cipher::Aes256Revision5,
        Cipher::Aes256Revision6,
    ];

    fn revision(self) -> u8 {
        match self {
            Cipher::Rc4Revision2 => 2,
            Cipher::Rc4Revision3 => 3,
            Cipher::Rc4Revision4 | Cipher::Aes128 => 4,
            Cipher::Aes256Revision5 => 5,
            Cipher::Aes256Revision6 => 6,
        }
    }

    fn key_length(self) -> usize {
        match self {
            Cipher::Rc4Revision2 => 5,
            Cipher::Aes256Revision5 | Cipher::Aes256Revision6 => 32,
            _ => 16,
        }
    }

    fn is_aes(self) -> bool {
        !matches!(
            self,
            Cipher::Rc4Revision2 | Cipher::Rc4Revision3 | Cipher::Rc4Revision4
        )
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Lock<'a> {
    pub cipher: Cipher,
    pub user_password: &'a str,
    pub plain_metadata: bool,
    pub plain_content: bool,
    pub object_stream: bool,
}

impl Lock<'_> {
    pub fn new(cipher: Cipher) -> Lock<'static> {
        Lock {
            cipher,
            user_password: "",
            plain_metadata: false,
            plain_content: false,
            object_stream: false,
        }
    }
}

struct Keys {
    file: Vec<u8>,
    entries: Vec<(&'static str, Vec<u8>)>,
}

fn rc4(key: &[u8], data: &[u8]) -> Vec<u8> {
    let mut state: Vec<u8> = (0..=255).collect();
    let mut j = 0;
    for i in 0..256 {
        j = (j + usize::from(state[i]) + usize::from(key[i % key.len()])) % 256;
        state.swap(i, j);
    }
    let (mut i, mut j) = (0, 0);
    data.iter()
        .map(|byte| {
            i = (i + 1) % 256;
            j = (j + usize::from(state[i])) % 256;
            state.swap(i, j);
            byte ^ state[(usize::from(state[i]) + usize::from(state[j])) % 256]
        })
        .collect()
}

fn padded(password: &[u8]) -> Vec<u8> {
    [password, &PADDING].concat()[..32].to_vec()
}

fn rc4_rounds(key: &[u8], data: &[u8], revision: u8) -> Vec<u8> {
    let last = if revision == 2 { 0 } else { 19 };
    (0..=last).fold(data.to_vec(), |data, round| {
        let key: Vec<u8> = key.iter().map(|byte| byte ^ round).collect();
        rc4(&key, &data)
    })
}

fn md5_key(input: &[u8], revision: u8, length: usize) -> Vec<u8> {
    let mut key = Md5::digest(input).to_vec();
    if revision > 2 {
        for _ in 0..50 {
            key = Md5::digest(&key[..length]).to_vec();
        }
    }
    key.truncate(length);
    key
}

fn keys_before_aes_256(lock: &Lock<'_>) -> Keys {
    let (revision, length) = (lock.cipher.revision(), lock.cipher.key_length());
    let user = padded(lock.user_password.as_bytes());
    let owner = rc4_rounds(
        &md5_key(&padded(OWNER_PASSWORD), revision, length),
        &user,
        revision,
    );
    let mut input = [&user[..], &owner, &PERMISSIONS.to_le_bytes(), &FILE_ID].concat();
    if revision == 4 && lock.plain_metadata {
        input.extend([0xFF; 4]);
    }
    let file = md5_key(&input, revision, length);
    let check = if revision == 2 {
        rc4(&file, &PADDING)
    } else {
        let hash = Md5::digest([&PADDING[..], &FILE_ID].concat());
        [&rc4_rounds(&file, &hash, revision)[..], &[0; 16]].concat()
    };
    Keys {
        file,
        entries: vec![("O", owner), ("U", check)],
    }
}

fn hash_256(revision: u8, password: &[u8], salt: &[u8], user: &[u8]) -> Vec<u8> {
    let mut key = Sha256::digest([password, salt, user].concat()).to_vec();
    if revision == 5 {
        return key;
    }
    let mut round = 0;
    loop {
        let mut data = [password, &key, user].concat().repeat(64);
        let length = data.len();
        cbc::Encryptor::<Aes128>::new_from_slices(&key[..16], &key[16..32])
            .unwrap()
            .encrypt_padded_mut::<NoPadding>(&mut data, length)
            .unwrap();
        let sum: u32 = data[..16].iter().map(|byte| u32::from(*byte)).sum();
        key = match sum % 3 {
            0 => Sha256::digest(&data).to_vec(),
            1 => Sha384::digest(&data).to_vec(),
            _ => Sha512::digest(&data).to_vec(),
        };
        round += 1;
        if round >= 64 && i32::from(data[length - 1]) <= round - 32 {
            key.truncate(32);
            return key;
        }
    }
}

fn keys_of_aes_256(lock: &Lock<'_>) -> Keys {
    let revision = lock.cipher.revision();
    let file = Sha256::digest(b"the key of the file").to_vec();
    let wrapped = |key: &[u8]| {
        cbc::Encryptor::<Aes256>::new_from_slices(key, &[0; 16])
            .unwrap()
            .encrypt_padded_vec_mut::<NoPadding>(&file)
    };
    let entries = |password: &[u8], salts: &[u8; 16], user: &[u8]| {
        let check = hash_256(revision, password, &salts[..8], user);
        let key = hash_256(revision, password, &salts[8..], user);
        ([&check[..], salts].concat(), wrapped(&key))
    };
    let (user, user_key) = entries(lock.user_password.as_bytes(), b"user-chkuser-key", &[]);
    let (owner, owner_key) = entries(OWNER_PASSWORD, b"ownr-chkownr-key", &user);
    let mut permissions = [0xFF; 16];
    permissions[..4].copy_from_slice(&PERMISSIONS.to_le_bytes());
    permissions[8] = if lock.plain_metadata { b'F' } else { b'T' };
    permissions[9..12].copy_from_slice(b"adb");
    let mut permissions = permissions.into();
    Aes256::new_from_slice(&file)
        .unwrap()
        .encrypt_block(&mut permissions);
    Keys {
        file,
        entries: vec![
            ("O", owner),
            ("U", user),
            ("OE", owner_key),
            ("UE", user_key),
            ("Perms", permissions.to_vec()),
        ],
    }
}

struct Writer {
    cipher: Cipher,
    key: Vec<u8>,
    out: Vec<u8>,
    offsets: Vec<(u32, usize)>,
}

impl Writer {
    /// With AES, the last byte is a carriage return, which a reader can take for the end of the line
    /// before `endstream`.
    fn encrypt(&self, id: u32, data: &[u8]) -> Vec<u8> {
        if self.cipher.key_length() == 32 {
            return aes_ending_with_a_return(|iv| {
                cbc::Encryptor::<Aes256>::new_from_slices(&self.key, iv)
                    .unwrap()
                    .encrypt_padded_vec_mut::<Pkcs7>(data)
            });
        }
        let mut input = [&self.key[..], &id.to_le_bytes()[..3], &[generation(id), 0]].concat();
        if self.cipher.is_aes() {
            input.extend(b"sAlT");
        }
        let key = &Md5::digest(input)[..(self.key.len() + 5).min(16)];
        if self.cipher.is_aes() {
            aes_ending_with_a_return(|iv| {
                cbc::Encryptor::<Aes128>::new_from_slices(key, iv)
                    .unwrap()
                    .encrypt_padded_vec_mut::<Pkcs7>(data)
            })
        } else {
            rc4(key, data)
        }
    }

    fn string(&self, id: u32, text: &str) -> String {
        hex(&self.encrypt(id, text.as_bytes()))
    }

    fn object(&mut self, id: u32, body: &[u8]) {
        self.offsets.push((id, self.out.len()));
        let head = format!("{id} {} obj\n", generation(id));
        self.out.extend(head.into_bytes());
        self.out.extend(body);
        self.out.extend(b"\nendobj\n");
    }

    fn stream(&mut self, id: u32, dict: &str, data: &[u8]) {
        let head = format!("<< {dict} >>\nstream\n");
        self.object(id, &[head.as_bytes(), data, b"\nendstream"].concat());
    }
}

fn generation(id: u32) -> u8 {
    if id == CONTENT.0 { CONTENT.1 } else { 0 }
}

fn aes_ending_with_a_return(encrypt: impl Fn(&[u8]) -> Vec<u8>) -> Vec<u8> {
    (0u32..)
        .map(|seed| {
            let iv = Md5::digest(seed.to_le_bytes());
            [&iv[..], &encrypt(&iv)].concat()
        })
        .find(|data| data.ends_with(b"\r"))
        .unwrap()
}

fn hex(bytes: &[u8]) -> String {
    let digits: String = bytes.iter().map(|byte| format!("{byte:02X}")).collect();
    format!("<{digits}>")
}

fn encrypt_dictionary(lock: &Lock<'_>, keys: &Keys) -> String {
    let revision = lock.cipher.revision();
    let (version, method) = match lock.cipher {
        Cipher::Rc4Revision2 => (1, None),
        Cipher::Rc4Revision3 => (2, None),
        Cipher::Rc4Revision4 => (4, Some("V2")),
        Cipher::Aes128 => (4, Some("AESV2")),
        Cipher::Aes256Revision5 | Cipher::Aes256Revision6 => (5, Some("AESV3")),
    };
    let length = lock.cipher.key_length();
    let mut dict = format!(
        "<< /Filter /Standard /V {version} /R {revision} /Length {} /P {PERMISSIONS}",
        length * 8
    );
    for (name, value) in &keys.entries {
        dict.push_str(&format!(" /{name} {}", hex(value)));
    }
    if let Some(method) = method {
        dict.push_str(&format!(
            " /CF << /StdCF << /CFM /{method} /AuthEvent /DocOpen /Length {length} >> >> \
             /StmF /StdCF /StrF /StdCF /EncryptMetadata {}",
            !lock.plain_metadata
        ));
    }
    dict + " >>"
}

pub fn pdf(text: &str, lock: &Lock<'_>) -> Vec<u8> {
    let keys = if lock.cipher.key_length() == 32 {
        keys_of_aes_256(lock)
    } else {
        keys_before_aes_256(lock)
    };
    let encrypt = encrypt_dictionary(lock, &keys);
    let mut file = Writer {
        cipher: lock.cipher,
        key: keys.file,
        out: b"%PDF-1.7\n%\xE2\xE3\xCF\xD3\n".to_vec(),
        offsets: Vec::new(),
    };
    let text_string = |id: u32, text: &str| {
        if lock.object_stream {
            format!("({text})")
        } else {
            file.string(id, text)
        }
    };
    let plain = [
        (
            1,
            format!(
                "<< /Type /Catalog /Pages 2 0 R /Metadata 7 0 R /Lang {} >>",
                text_string(1, "en")
            ),
        ),
        (2, "<< /Type /Pages /Kids [5 0 R] /Count 1 >>".to_owned()),
        (
            3,
            "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_owned(),
        ),
        (
            4,
            format!(
                "<< /Title {} /Author {} >>",
                text_string(4, "Locked Notes"),
                text_string(4, "A. Writer")
            ),
        ),
        (
            5,
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Contents 6 1 R \
             /Resources << /Font << /F1 3 0 R >> >> >>"
                .to_owned(),
        ),
    ];

    let content = format!("BT /F1 11 Tf 50 780 Td ({text}) Tj ET");
    let content = if lock.plain_content {
        file.stream(
            CONTENT.0,
            "/Length 9 0 R /Filter [/Crypt] /DecodeParms [<< /Name /Identity >>]",
            content.as_bytes(),
        );
        content.into_bytes()
    } else {
        let data = file.encrypt(CONTENT.0, content.as_bytes());
        file.stream(CONTENT.0, "/Length 9 0 R", &data);
        data
    };
    let metadata = b"<x:xmpmeta xmlns:x=\"adobe:ns:meta/\"/>";
    let metadata = if lock.plain_metadata {
        metadata.to_vec()
    } else {
        file.encrypt(7, metadata)
    };
    let dict = format!(
        "/Type /Metadata /Subtype /XML /Length {}{}",
        metadata.len(),
        if lock.plain_metadata {
            " /Filter [/Crypt] /DecodeParms [<< /Name /Identity >>]"
        } else {
            ""
        }
    );
    file.stream(7, &dict, &metadata);
    file.object(8, encrypt.as_bytes());
    file.object(9, content.len().to_string().as_bytes());

    let trailer = format!(
        "/Root 1 0 R /Info 4 0 R /Encrypt 8 0 R /ID [{0} {0}]",
        hex(&FILE_ID)
    );
    if lock.object_stream {
        finish_with_streams(file, &plain, &trailer)
    } else {
        finish_with_a_table(file, &plain, &trailer)
    }
}

fn finish_with_a_table(mut file: Writer, objects: &[(u32, String)], trailer: &str) -> Vec<u8> {
    for (id, body) in objects {
        file.object(*id, body.as_bytes());
    }
    let table = file.out.len();
    file.offsets.sort_unstable();
    let rows: String = file
        .offsets
        .iter()
        .map(|(id, offset)| format!("{offset:010} {:05} n \n", generation(*id)))
        .collect();
    file.out.extend(
        format!(
            "xref\n0 10\n0000000000 65535 f \n{rows}trailer\n<< /Size 10 {trailer} >>\n\
             startxref\n{table}\n%%EOF\n"
        )
        .into_bytes(),
    );
    file.out
}

fn finish_with_streams(mut file: Writer, objects: &[(u32, String)], trailer: &str) -> Vec<u8> {
    let (mut index, mut bodies) = (String::new(), String::new());
    for (id, body) in objects {
        index.push_str(&format!("{id} {} ", bodies.len()));
        bodies.push_str(&format!("{body} "));
    }
    let data = file.encrypt(10, format!("{index}{bodies}").as_bytes());
    let dict = format!(
        "/Type /ObjStm /N {} /First {} /Length {}",
        objects.len(),
        index.len(),
        data.len()
    );
    file.stream(10, &dict, &data);

    let table = file.out.len();
    file.offsets.push((11, table));
    let mut rows = [[0; 6]; 12];
    let mut row = |id: usize, kind: u8, value: usize, index: usize| {
        let value = u32::try_from(value).unwrap().to_be_bytes();
        rows[id][0] = kind;
        rows[id][1..5].copy_from_slice(&value);
        rows[id][5] = index as u8;
    };
    for (place, (id, _)) in objects.iter().enumerate() {
        row(*id as usize, 2, 10, place);
    }
    for (id, offset) in &file.offsets {
        row(*id as usize, 1, *offset, generation(*id).into());
    }
    let rows = rows.concat();
    let dict = format!(
        "/Type /XRef /Size 12 /W [1 4 1] {trailer} /Length {}",
        rows.len()
    );
    file.stream(11, &dict, &rows);
    file.out
        .extend(format!("startxref\n{table}\n%%EOF\n").into_bytes());
    file.out
}
