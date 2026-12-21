//! The test devices of the MTP firmware bands: the folder that an MTP Kindle or an Android
//! Tolino of line A4 shows over MTP (the private notes `kindle-files-and-connection.md` and
//! `tolino.md`). The checks of `cargo test` serve the folder through the virtual device of
//! `mtp-rs` (`ryn_mtp::testing`), and the checks in the Linux VM through a USB gadget
//! (`ryn-make-fixtures --mtp-device <band> <folder>`).
//!
//! The folder holds only what the band shows: `system/` is in the folder of a band that may
//! show it (5.16.6 to 5.16.21), and in no other. The responder hides the rest.

use std::fs;
use std::path::Path;

use crate::books::BookSpec;
use crate::kindle::{KindleBook, KrdsHighlight, kindle_mobi, krds_annotations, krds_reading_state};

/// An MTP firmware band of the Kindle, or the Android Tolino of line A4.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Band {
    /// Scribe (2022) 5.16.3 and 5.16.3.1: `system/` is hidden.
    Kindle5_16_3,
    /// 5.16.6 to 5.16.21: Readwyn does not know whether these builds hide `system/`; the test
    /// device shows it, with `system/version.txt` of 5.16.6.
    Kindle5_16_6,
    /// 5.17.1 to 5.19.x: `system/` is hidden.
    Kindle5_17_1,
    /// 5.20.x: `system/` and `system/.book_state/` are hidden, the transfer of `.aa` and
    /// `.aax` is refused, and the highlight of Dune has a colour.
    Kindle5_20,
    /// The Android Tolino of line A4 (firmware 15.1.0 to 16.2.2).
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

    /// The Kindle bands.
    pub const KINDLE: [Band; 4] = [
        Band::Kindle5_16_3,
        Band::Kindle5_16_6,
        Band::Kindle5_17_1,
        Band::Kindle5_20,
    ];

    /// The name of the band on the command line: `5.16.3`, `5.16.6`, `5.17.1`, `5.20`,
    /// `tolino-a4`.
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

    /// The firmware of the test device.
    pub fn firmware(self) -> &'static str {
        match self {
            Band::Kindle5_16_3 => "5.16.3",
            Band::Kindle5_16_6 => "5.16.6",
            Band::Kindle5_17_1 => "5.17.1.0.2",
            Band::Kindle5_20 => "5.20.2.0.1",
            Band::TolinoA4 => "16.2.2",
        }
    }

    /// True if the band shows `system/` over MTP.
    pub fn shows_system(self) -> bool {
        self == Band::Kindle5_16_6
    }

    /// The folders of the storage that the responder of the band hides, with everything
    /// under them. A transfer into one of them fails.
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

    /// The extensions whose transfer the responder blocks: `.aa` and `.aax` from 5.19.2.
    pub fn blocked_extensions(self) -> &'static [&'static str] {
        match self {
            Band::Kindle5_20 => &["aa", "aax"],
            _ => &[],
        }
    }
}

/// The book of the Kindle test devices with a highlight in its `.sdr` folder.
pub const DUNE_PATH: &str = "documents/Dune - Frank Herbert.mobi";
/// The annotation file of [`DUNE_PATH`] (MOBI 7: `.mbp1`).
pub const DUNE_ANNOTATIONS: &str = "documents/Dune - Frank Herbert.sdr/Dune - Frank Herbert.mbp1";
/// The reading-state file of Dune, with the last-read position in the middle of the text.
pub const DUNE_READING_STATE: &str = "documents/Dune - Frank Herbert.sdr/Dune - Frank Herbert.mbs";
/// A book that is not in the standard library, without a `.sdr` folder.
pub const OTHER_PATH: &str = "documents/Not Here - Nobody.mobi";
/// A PDF: the mirror holds an empty stand-in for it.
pub const PDF_PATH: &str = "documents/Kindle Notes.pdf";
/// The text of the highlight of Dune.
pub const DUNE_HIGHLIGHT: &str = "sand sand sand";
/// The EPUB of the Tolino test device. Its name starts with the author, as the name of a
/// book that Readwyn sends: only the title of its package names the entry of `notes.txt`
/// (`ryn_device::titles::by_title`).
pub const TOLINO_BOOK: &str = "Books/Jane Austen - Emma.epub";

/// The marked text of the one highlight of `notes.txt` of the Tolino test device.
pub const TOLINO_HIGHLIGHT: &str = "Emma Woodhouse, handsome, clever, and rich.";

/// The Dune of the standard library (`crate::calibre::standard_books`, book 1) as a MOBI 7
/// book of a Kindle.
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

/// Writes the test device of `band` into the folder `folder`.
pub fn write_device(band: Band, folder: &Path) -> std::io::Result<()> {
    fs::create_dir_all(folder)?;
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

/// The Android Tolino of line A4: `.adobe-digital-editions/device.xml` with the firmware,
/// `.tolino/`, `Books/` with an EPUB, and a `notes.txt` with one English highlight of the
/// EPUB, in the form of firmware 16.2.2 (`ryn_device::android_tolino_notes`).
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
