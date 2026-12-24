#[derive(Clone, Copy)]
pub enum Packing {
    Copy,
    /// Stored chunks, of which only the first resets the dictionary. `dictionary` is the property
    /// byte: 16 is 1 MiB, and each 2 more double it.
    Lzma2 {
        dictionary: u8,
    },
}

impl Packing {
    fn pack(self, data: &[u8]) -> Vec<u8> {
        match self {
            Packing::Copy => data.to_vec(),
            Packing::Lzma2 { .. } => {
                let mut out = Vec::with_capacity(data.len() + data.len() / 1000 + 4);
                for (i, chunk) in data.chunks(1 << 16).enumerate() {
                    out.push(if i == 0 { 1 } else { 2 });
                    out.extend(((chunk.len() - 1) as u16).to_be_bytes());
                    out.extend(chunk);
                }
                out.push(0);
                out
            }
        }
    }

    fn streams(self, offset: usize, packed: usize, unpacked: usize) -> Vec<u8> {
        let mut out = vec![0x06];
        out.extend(number(offset));
        out.extend([0x01, 0x09]);
        out.extend(number(packed));
        out.extend([0x00, 0x07, 0x0B, 0x01, 0x00, 0x01]);
        match self {
            Packing::Copy => out.extend([0x01, 0x00]),
            Packing::Lzma2 { dictionary } => out.extend([0x21, 0x21, 0x01, dictionary]),
        }
        out.push(0x0C);
        out.extend(number(unpacked));
        out.push(0x00);
        out
    }
}

fn number(value: usize) -> Vec<u8> {
    let mut out = vec![0xFF];
    out.extend((value as u64).to_le_bytes());
    out
}

fn crc(data: &[u8]) -> [u8; 4] {
    let mut crc = flate2::Crc::new();
    crc.update(data);
    crc.sum().to_le_bytes()
}

/// `None` is a folder. `7zz` cannot make every order: it stores the folders apart from the files.
pub fn cb7(entries: &[(&str, Option<&[u8]>)], block: Packing, header: Option<Packing>) -> Vec<u8> {
    let files: Vec<&[u8]> = entries.iter().filter_map(|(_, bytes)| *bytes).collect();
    let data = files.concat();
    let mut body = block.pack(&data);

    let mut plain = vec![0x01, 0x04];
    plain.extend(block.streams(0, body.len(), data.len()));
    plain.extend([0x08, 0x0D]);
    plain.extend(number(files.len()));
    plain.push(0x09);
    for file in &files[..files.len() - 1] {
        plain.extend(number(file.len()));
    }
    plain.extend([0x0A, 0x01]);
    for file in &files {
        plain.extend(crc(file));
    }
    plain.extend([0x00, 0x00, 0x05]);
    plain.extend(number(entries.len()));
    let mut folders = vec![0u8; entries.len().div_ceil(8)];
    for (i, _) in entries.iter().enumerate().filter(|(_, e)| e.1.is_none()) {
        folders[i / 8] |= 0x80 >> (i % 8);
    }
    plain.push(0x0E);
    plain.extend(number(folders.len()));
    plain.extend(folders);
    let names: Vec<u8> = entries
        .iter()
        .flat_map(|(name, _)| name.encode_utf16().chain([0]))
        .flat_map(u16::to_le_bytes)
        .collect();
    plain.push(0x11);
    plain.extend(number(names.len() + 1));
    plain.push(0x00);
    plain.extend(names);
    plain.extend([0x00, 0x00]);

    let next = match header {
        None => plain,
        Some(packing) => {
            let packed = packing.pack(&plain);
            let mut next = vec![0x17];
            next.extend(packing.streams(body.len(), packed.len(), plain.len()));
            next.push(0x00);
            body.extend(packed);
            next
        }
    };
    file_of(&body, &next)
}

pub fn file_of(body: &[u8], next: &[u8]) -> Vec<u8> {
    let mut start = (body.len() as u64).to_le_bytes().to_vec();
    start.extend((next.len() as u64).to_le_bytes());
    start.extend(crc(next));
    let mut out = b"7z\xBC\xAF\x27\x1C\x00\x04".to_vec();
    out.extend(crc(&start));
    out.extend(start);
    out.extend(body);
    out.extend(next);
    out
}
