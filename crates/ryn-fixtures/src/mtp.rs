use std::fs;
use std::path::Path;

use crate::books::BookSpec;
use crate::kindle::{KindleBook, KrdsHighlight, kindle_mobi, krds_annotations, krds_reading_state};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Band {
    Kindle5_16_3,
    /// Readwyn does not know whether 5.16.6 to 5.16.21 hide `system/`; the test device shows it.
    Kindle5_16_6,
    Kindle5_17_1,
    Kindle5_20,
    TolinoA4,
}

impl Band {
    pub const ALL: [Band; 5] = [
        Band::Kindle5_16_3,
        Band::Kindle5_16_6,
        Band::Kindle5_17_1,
        Band::Kindle5_20,
        Band::TolinoA4,
    ];

    pub const KINDLE: [Band; 4] = [
        Band::Kindle5_16_3,
        Band::Kindle5_16_6,
        Band::Kindle5_17_1,
        Band::Kindle5_20,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Band::Kindle5_16_3 => "5.16.3",
            Band::Kindle5_16_6 => "5.16.6",
            Band::Kindle5_17_1 => "5.17.1",
            Band::Kindle5_20 => "5.20",
            Band::TolinoA4 => "tolino-a4",
        }
    }

    pub fn parse(name: &str) -> Option<Band> {
        Band::ALL.into_iter().find(|b| b.name() == name)
    }

    pub fn is_kindle(self) -> bool {
        self != Band::TolinoA4
    }

    pub fn firmware(self) -> &'static str {
        match self {
            Band::Kindle5_16_3 => "5.16.3",
            Band::Kindle5_16_6 => "5.16.6",
            Band::Kindle5_17_1 => "5.17.1.0.2",
            Band::Kindle5_20 => "5.20.2.0.1",
            Band::TolinoA4 => "16.2.2",
        }
    }

    pub fn shows_system(self) -> bool {
        self == Band::Kindle5_16_6
    }

    pub fn hidden(self) -> &'static [&'static str] {
        match self {
            Band::Kindle5_16_3 => &[
                "system",
                "voice",
                ".notebooks",
                ".sync",
                ".backups",
                ".toBeDeletedSync",
            ],
            Band::Kindle5_16_6 => &["lost+found", ".hidden"],
            Band::Kindle5_17_1 => &["lost+found", ".hidden", "system", "voice", ".kss"],
            Band::Kindle5_20 => &[
                "lost+found",
                ".hidden",
                "system",
                "voice",
                ".kss",
                ".active_content_sandbox",
                "system/.assets",
                "system/kdis",
                "system/sync",
                ".bcache",
                "system/.book_state",
            ],
            Band::TolinoA4 => &[],
        }
    }

    pub fn blocked_extensions(self) -> &'static [&'static str] {
        match self {
            Band::Kindle5_20 => &["aa", "aax"],
            _ => &[],
        }
    }
}

pub const DUNE_PATH: &str = "documents/Dune - Frank Herbert.mobi";
pub const DUNE_ANNOTATIONS: &str = "documents/Dune - Frank Herbert.sdr/Dune - Frank Herbert.mbp1";
pub const DUNE_READING_STATE: &str = "documents/Dune - Frank Herbert.sdr/Dune - Frank Herbert.mbs";
pub const OTHER_PATH: &str = "documents/Not Here - Nobody.mobi";
pub const PDF_PATH: &str = "documents/Kindle Notes.pdf";
pub const DUNE_HIGHLIGHT: &str = "sand sand sand";
/// The name starts with the author, as Readwyn sends it, so only the title of the package names the
/// entry of `notes.txt`.
pub const TOLINO_BOOK: &str = "Books/Jane Austen - Emma.epub";

pub const TOLINO_HIGHLIGHT: &str = "Emma Woodhouse, handsome, clever, and rich.";

pub fn dune() -> KindleBook {
    let spec = crate::calibre::standard_books()
        .into_iter()
        .find(|b| b.id == 1)
        .expect("the standard library has book 1")
        .spec;
    KindleBook::new(DUNE_PATH, spec, 0x00D0_0E01)
}

fn write(folder: &Path, relative: &str, bytes: &[u8]) -> std::io::Result<()> {
    let file = folder.join(relative);
    if let Some(parent) = file.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(file, bytes)
}

pub fn write_device(band: Band, folder: &Path) -> std::io::Result<()> {
    fs::create_dir_all(folder)?;
    if fs::read_dir(folder)?.next().is_some() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::AlreadyExists,
            format!("{} is not empty", folder.display()),
        ));
    }
    if band == Band::TolinoA4 {
        return write_tolino(folder);
    }
    let dune = dune();
    write(folder, &dune.path, &kindle_mobi(&dune.spec, dune.uid))?;
    let start = dune.position_of(DUNE_HIGHLIGHT, 0);
    write(
        folder,
        DUNE_ANNOTATIONS,
        &krds_annotations(&[KrdsHighlight {
            start,
            end: start + DUNE_HIGHLIGHT.len() as u32,
            time: 1_791_201_600_000,
            color: (band == Band::Kindle5_20).then(|| "blue".to_owned()),
        }]),
    )?;
    write(
        folder,
        DUNE_READING_STATE,
        &krds_reading_state(dune.html().len() as u32 / 2, 1_791_201_700_000),
    )?;
    let mut other = BookSpec::new("Not Here", "Nobody");
    other.chapters = vec![vec!["Only on the Kindle.".into()]];
    write(folder, OTHER_PATH, &kindle_mobi(&other, 9))?;
    write(
        folder,
        PDF_PATH,
        &crate::books::pdf(&BookSpec::new("Kindle Notes", "Amazon")),
    )?;
    write(
        folder,
        "documents/My Clippings.txt",
        "\u{feff}Not Here (Nobody)\r\n- Your Highlight on Location 1-2 | Added on Monday, January 4, 2027 9:19:21 AM\r\n\r\nOnly on the Kindle.\r\n==========\r\n"
            .as_bytes(),
    )?;
    if band.shows_system() {
        write(
            folder,
            "system/version.txt",
            format!("Kindle {} (2961640005 0051)\n", band.firmware()).as_bytes(),
        )?;
        fs::create_dir_all(folder.join("system/thumbnails"))?;
    }
    Ok(())
}

fn write_tolino(folder: &Path) -> std::io::Result<()> {
    write(
        folder,
        ".adobe-digital-editions/device.xml",
        concat!(
            "<?xml version=\"1.0\"?>\n",
            "<adept:deviceInfo xmlns:adept=\"http://ns.adobe.com/adept\">\n",
            "  <adept:deviceClass>tolino</adept:deviceClass>\n",
            "  <adept:deviceSerial>0000000000</adept:deviceSerial>\n",
            "  <adept:deviceName>tolino</adept:deviceName>\n",
            "  <adept:deviceType>mobile</adept:deviceType>\n",
            "  <adept:version name=\"tolino\" value=\"16.2.2\"/>\n",
            "</adept:deviceInfo>\n"
        )
        .as_bytes(),
    )?;
    write(folder, ".tolino/ctm.csv", b"")?;
    let mut emma = BookSpec::new("Emma", "Jane Austen");
    emma.chapters = vec![vec![TOLINO_HIGHLIGHT.into()]];
    write(folder, TOLINO_BOOK, &crate::books::epub(&emma))?;
    let notes = format!(
        "Emma (Austen, Jane)\nHighlight\u{a0}on page\u{a0}1: \n\"{TOLINO_HIGHLIGHT}\"\nAdded on\u{a0}09/28/2026 | 13:01\n\n-----------------------------------\n\n"
    );
    write(folder, "notes.txt", notes.as_bytes())?;
    Ok(())
}

#[cfg(test)]
#[path = "mtp_tests.rs"]
mod tests;
