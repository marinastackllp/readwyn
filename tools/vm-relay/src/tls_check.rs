//! TLS 1.3 sends one `change_cipher_spec` (20) in clear in its compatibility mode, so the check
//! allows it.

use std::collections::BTreeSet;
use std::fmt;
use std::path::Path;

use ryn_parse::bytes::Cursor;

pub const TLS13: u16 = 0x0304;
pub const X25519MLKEM768: u16 = 0x11ec;

const FRAME_WORDS: [&str; 8] = [
    "\"mac_id\"",
    "\"server_id\"",
    "\"Hello\"",
    "\"Greeting\"",
    "\"Call\"",
    "\"Reply\"",
    "\"Welcome\"",
    "\"mac_name\"",
];

#[derive(Debug, Default, PartialEq)]
pub struct Connection {
    pub offered_groups: Vec<u16>,
    pub client_shares: Vec<u16>,
    pub version: Option<u16>,
    pub group: Option<u16>,
    pub clear_records: usize,
    pub sealed_records: usize,
    pub readable_frames: Vec<String>,
    pub problems: Vec<String>,
}

impl Connection {
    pub fn passes(&self) -> bool {
        self.version == Some(TLS13)
            && self.group == Some(X25519MLKEM768)
            && self.offered_groups == [X25519MLKEM768]
            && self.client_shares == [X25519MLKEM768]
            && self.clear_records == 0
            && self.sealed_records > 0
            && self.readable_frames.is_empty()
            && self.problems.is_empty()
    }
}

impl fmt::Display for Connection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let hex = |v: &[u16]| {
            v.iter()
                .map(|g| format!("0x{g:04x}"))
                .collect::<Vec<_>>()
                .join(",")
        };
        write!(
            f,
            "version {} group {} offered [{}] shares [{}] sealed {} clear {} readable [{}]",
            self.version.map_or("none".into(), |v| format!("0x{v:04x}")),
            self.group.map_or("none".into(), |g| format!("0x{g:04x}")),
            hex(&self.offered_groups),
            hex(&self.client_shares),
            self.sealed_records,
            self.clear_records,
            self.readable_frames.join(","),
        )?;
        for problem in &self.problems {
            write!(f, " problem: {problem}")?;
        }
        Ok(())
    }
}

pub fn check(up: &[u8], down: &[u8]) -> Connection {
    let mut found = Connection::default();
    match records(up) {
        Ok(records) => match records.first() {
            Some((22, body)) if body.first() == Some(&1) => client_hello(body, &mut found),
            _ => found.problems.push("the client sent no ClientHello".into()),
        },
        Err(e) => found.problems.push(format!("client: {e}")),
    }
    match records(down) {
        Ok(records) => {
            match records.first() {
                Some((22, body)) if body.first() == Some(&2) => server_hello(body, &mut found),
                _ => found.problems.push("the server sent no ServerHello".into()),
            }
            for (kind, _) in records.iter().skip(1) {
                match kind {
                    23 => found.sealed_records += 1,
                    20 => {}
                    _ => found.clear_records += 1,
                }
            }
        }
        Err(e) => found.problems.push(format!("server: {e}")),
    }
    if let Ok(records) = records(up) {
        for (kind, _) in records.iter().skip(1) {
            match kind {
                23 => found.sealed_records += 1,
                20 => {}
                _ => found.clear_records += 1,
            }
        }
    }
    for word in FRAME_WORDS {
        if contains(up, word.as_bytes()) || contains(down, word.as_bytes()) {
            found
                .readable_frames
                .push(word.trim_matches('"').to_owned());
        }
    }
    found
}

pub fn captured_names(dir: &Path) -> std::io::Result<Vec<String>> {
    let mut names = BTreeSet::new();
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        if let Some(stem) = path.file_stem().and_then(|stem| stem.to_str())
            && let Some(name) = stem
                .strip_suffix("-up")
                .or_else(|| stem.strip_suffix("-down"))
        {
            names.insert(name.to_owned());
        }
    }
    let mut names: Vec<String> = names.into_iter().collect();
    names.sort_by_key(|n| n.parse::<u64>().unwrap_or(u64::MAX));
    Ok(names)
}

pub fn check_folder(dir: &Path) -> std::io::Result<Vec<(String, Connection)>> {
    let mut out = Vec::new();
    for name in captured_names(dir)? {
        let mut unread = Vec::new();
        let mut read = |side: &str| {
            let file = format!("{name}-{side}.bin");
            std::fs::read(dir.join(&file)).unwrap_or_else(|error| {
                unread.push(format!("{file}: {error}"));
                Vec::new()
            })
        };
        let (up, down) = (read("up"), read("down"));
        let mut found = check(&up, &down);
        found.problems.extend(unread);
        out.push((name, found));
    }
    Ok(out)
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack.windows(needle.len()).any(|w| w == needle)
}

fn records(bytes: &[u8]) -> Result<Vec<(u8, &[u8])>, String> {
    let mut out = Vec::new();
    let mut at = 0;
    while at + 5 <= bytes.len() {
        let kind = bytes[at];
        if !(20..=24).contains(&kind) || bytes[at + 1] != 3 {
            return Err(format!("no TLS record at byte {at}"));
        }
        let len = u16::from_be_bytes([bytes[at + 3], bytes[at + 4]]) as usize;
        let Some(fragment) = bytes.get(at + 5..at + 5 + len) else {
            break;
        };
        out.push((kind, fragment));
        at += 5 + len;
    }
    Ok(out)
}

fn vec8<'a>(r: &mut Cursor<'a>) -> Option<&'a [u8]> {
    let n = r.u8()? as usize;
    r.take(n)
}

fn vec16<'a>(r: &mut Cursor<'a>) -> Option<&'a [u8]> {
    let n = r.be_u16()? as usize;
    r.take(n)
}

fn extensions(data: &[u8]) -> Vec<(u16, &[u8])> {
    let mut r = Cursor::new(data);
    let mut out = Vec::new();
    while let (Some(kind), Some(body)) = (r.be_u16(), vec16(&mut r)) {
        out.push((kind, body));
    }
    out
}

fn u16s(data: &[u8]) -> Vec<u16> {
    data.chunks_exact(2)
        .map(|c| u16::from_be_bytes([c[0], c[1]]))
        .collect()
}

fn client_hello(handshake: &[u8], found: &mut Connection) {
    let parsed = (|| {
        let mut r = Cursor::at(handshake, 4);
        r.take(2 + 32)?;
        vec8(&mut r)?;
        vec16(&mut r)?;
        vec8(&mut r)?;
        Some(extensions(vec16(&mut r)?))
    })();
    let Some(exts) = parsed else {
        found.problems.push("the ClientHello does not parse".into());
        return;
    };
    for (kind, body) in exts {
        match kind {
            0x000a => {
                let mut r = Cursor::new(body);
                found.offered_groups = vec16(&mut r).map(u16s).unwrap_or_default();
            }
            0x0033 => {
                let mut r = Cursor::new(body);
                let Some(list) = vec16(&mut r) else { continue };
                let mut shares = Cursor::new(list);
                while let (Some(group), Some(_)) = (shares.be_u16(), vec16(&mut shares)) {
                    found.client_shares.push(group);
                }
            }
            _ => {}
        }
    }
}

fn server_hello(handshake: &[u8], found: &mut Connection) {
    let parsed = (|| {
        let mut r = Cursor::at(handshake, 4);
        r.take(2 + 32)?;
        vec8(&mut r)?;
        r.take(2 + 1)?;
        Some(extensions(vec16(&mut r)?))
    })();
    let Some(exts) = parsed else {
        found.problems.push("the ServerHello does not parse".into());
        return;
    };
    for (kind, body) in exts {
        match kind {
            0x002b if body.len() == 2 => {
                found.version = Some(u16::from_be_bytes([body[0], body[1]]))
            }
            0x0033 if body.len() >= 2 => found.group = Some(u16::from_be_bytes([body[0], body[1]])),
            _ => {}
        }
    }
}

#[cfg(test)]
#[path = "tls_check_tests.rs"]
mod tests;
