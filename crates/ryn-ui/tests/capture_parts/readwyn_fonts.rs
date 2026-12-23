use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use ryn_api::Script;
use skrifa::MetadataProvider;
use skrifa::string::StringId;

pub(crate) const VARIABLE: &str = "RYN_SCRIPT_FONTS";

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ReadwynFont {
    pub(crate) script: Script,
    pub(crate) files: Vec<PathBuf>,
    pub(crate) families: Vec<String>,
    pub(crate) serif_families: Vec<String>,
}

pub(crate) fn readwyn_fonts() -> &'static [ReadwynFont] {
    static FONTS: OnceLock<Vec<ReadwynFont>> = OnceLock::new();
    FONTS.get_or_init(|| match std::env::var_os(VARIABLE) {
        Some(folder) if !folder.is_empty() => {
            let fonts = fonts_in(Path::new(&folder));
            for font in &fonts {
                eprintln!(
                    "capture: the Readwyn font of {:?}: {} files, {:?} and {:?}",
                    font.script,
                    font.files.len(),
                    font.families,
                    font.serif_families
                );
            }
            fonts
        }
        _ => Vec::new(),
    })
}

pub(crate) fn readwyn_font(script: Script) -> Option<&'static ReadwynFont> {
    readwyn_fonts().iter().find(|f| f.script == script)
}

pub(crate) fn readwyn_faces(script: Script) -> Option<Vec<Vec<u8>>> {
    let font = readwyn_font(script)?;
    Some(
        font.files
            .iter()
            .filter_map(|path| match std::fs::read(path) {
                Ok(bytes) => Some(bytes),
                Err(e) => {
                    eprintln!("capture: {}: {e}", path.display());
                    None
                }
            })
            .collect(),
    )
}

pub(crate) fn fonts_in(folder: &Path) -> Vec<ReadwynFont> {
    Script::ALL
        .into_iter()
        .filter_map(|script| font_in(&folder.join(script.id()), script))
        .collect()
}

fn font_in(folder: &Path, script: Script) -> Option<ReadwynFont> {
    let mut paths: Vec<PathBuf> = std::fs::read_dir(folder)
        .ok()?
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|path| is_font_file(path))
        .collect();
    paths.sort();
    let mut font = ReadwynFont {
        script,
        files: Vec::new(),
        families: Vec::new(),
        serif_families: Vec::new(),
    };
    for path in paths {
        let family = std::fs::read(&path)
            .map_err(|e| e.to_string())
            .and_then(|bytes| family_of(&bytes));
        let family = match family {
            Ok(family) => family,
            Err(e) => {
                eprintln!("capture: {}: {e}", path.display());
                continue;
            }
        };
        let list = if is_serif(&family) {
            &mut font.serif_families
        } else {
            &mut font.families
        };
        if !list.contains(&family) {
            list.push(family);
        }
        font.files.push(path);
    }
    (!font.files.is_empty()).then_some(font)
}

pub(crate) fn is_font_file(path: &Path) -> bool {
    path.is_file()
        && path.extension().and_then(|e| e.to_str()).is_some_and(|e| {
            // Not UI text: file extensions.
            ["ttf", "otf", "ttc"].contains(&e.to_ascii_lowercase().as_str())
        })
}

pub(crate) fn is_serif(family: &str) -> bool {
    // Not UI text: a word of the names of font families ("Noto Serif JP").
    family.split_whitespace().any(|word| word == "Serif")
}

pub(crate) fn family_of(bytes: &[u8]) -> Result<String, String> {
    let font = skrifa::FontRef::from_index(bytes, 0).map_err(|e| e.to_string())?;
    [StringId::TYPOGRAPHIC_FAMILY_NAME, StringId::FAMILY_NAME]
        .into_iter()
        .find_map(|id| {
            font.localized_strings(id)
                .english_or_first()
                .map(|name| name.chars().collect::<String>())
                .filter(|name| !name.trim().is_empty())
        })
        .ok_or_else(|| "the face has no family name".to_owned())
}
