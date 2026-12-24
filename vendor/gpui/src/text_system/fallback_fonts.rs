//! Readwyn: the fallbacks of cosmic-text, for the text system of Linux and for the painter of
//! the pictures of `ryn-ui` on Linux and Windows (`READWYN.md`, "The fallbacks of a family").

use collections::HashMap;
use cosmic_text::{
    Fallback, FontSystem, PlatformFallback,
    fontdb::{Database, FaceInfo, Style, Weight},
};

/// Readwyn: the fallbacks of cosmic-text with the families of the app first, before the
/// fallbacks of the platform for each script (`READWYN.md`, "The fallbacks of a family").
struct ReadwynFallback {
    families: &'static [&'static str],
    /// The fallbacks of a character of no script, such as "。" or "⋯": in a language of Han
    /// characters, the families of the app first (`common_fallbacks`).
    common: &'static [&'static str],
    /// The list of each script, made once.
    scripts: parking_lot::Mutex<HashMap<unicode_script::Script, &'static [&'static str]>>,
}

impl Fallback for ReadwynFallback {
    fn common_fallback(&self) -> &[&'static str] {
        self.common
    }

    fn forbidden_fallback(&self) -> &[&'static str] {
        PlatformFallback.forbidden_fallback()
    }

    fn script_fallback(&self, script: unicode_script::Script, locale: &str) -> &[&'static str] {
        let mut scripts = self.scripts.lock();
        scripts.entry(script).or_insert_with(|| {
            let platform = PlatformFallback.script_fallback(script, locale);
            let mut list = self.families.to_vec();
            list.extend(platform.iter().copied().filter(|f| !self.families.contains(f)));
            Box::leak(list.into_boxed_slice())
        })
    }
}

/// Readwyn: the fallbacks of a character of no script (a mark or a symbol that the font of
/// the text lacks). cosmic-text shapes each part between two places of a line break as one
/// word, and looks for a fallback by the scripts of its letters. A mark after a Latin word
/// ("Kindle，", "43%。") is in a word without a script, so only the common fallbacks served
/// it: the first font of the database with the mark, often a Japanese or Simplified Chinese
/// font, whose "，" and "。" sit low at the left of the cell. Japanese, Chinese, and Korean
/// give such a mark the forms of the language, so in these languages the families of the
/// app come first, as they do for a Han character (`READWYN.md`, "The fallbacks of a
/// family"). In other languages the marks keep the common fallbacks of the platform.
fn common_fallbacks(families: &'static [&'static str], locale: &str) -> &'static [&'static str] {
    let platform = PlatformFallback.common_fallback();
    let language = locale.split(['-', '_']).next().unwrap_or_default();
    let first: &[&'static str] = if matches!(language, "ja" | "ko" | "zh") {
        families
    } else {
        &[]
    };
    let mut list = first.to_vec();
    list.extend(platform.iter().copied().filter(|f| !first.contains(f)));
    Box::leak(list.into_boxed_slice())
}

/// Readwyn: makes the font system again with the same database, `families` before the
/// fallbacks of the platform, and `locale`. The ids of the faces stay valid.
pub fn set_font_fallbacks(
    system: &mut FontSystem,
    families: &[String],
    locale: &str,
) -> &'static [&'static str] {
    let families: &'static [&'static str] = Box::leak(
        families
            .iter()
            .map(|family| &*Box::leak(family.clone().into_boxed_str()))
            .collect::<Vec<&'static str>>()
            .into_boxed_slice(),
    );
    let empty = FontSystem::new_with_locale_and_db(locale.to_owned(), Database::new());
    let (_, db) = std::mem::replace(system, empty).into_locale_and_db();
    *system = FontSystem::new_with_locale_and_db_and_fallback(
        locale.to_owned(),
        db,
        ReadwynFallback {
            families,
            common: common_fallbacks(families, locale),
            scripts: parking_lot::Mutex::default(),
        },
    );
    families
}

/// Readwyn: cosmic-text takes a family of the fallbacks only in a face of the weight and
/// the style of the text (`READWYN.md`, "The fallbacks of a family").
///
/// The small fonts of the scripts of Readwyn have one weight, so a Tamil text of weight
/// 500 or 600 skipped them, and took the first font of the system with Tamil letters,
/// which drew some Tamil words wrong: the pulli of "தேடல்”" did not show. Each family of
/// the fallbacks gets a face of each weight from 100 to 900: a copy of its face with the
/// nearest weight, with the same data. A weight that the family has keeps its own face.
///
/// The fonts of Japanese, Chinese, and Korean have no italic face, so an italic text
/// found no fallback for "「" and "」", and drew empty boxes. A family of the fallbacks
/// without an italic or an oblique face gets one: a copy of each upright face, which
/// draws its letters upright.
pub fn fill_fallback_faces(db: &mut Database, families: &[&str]) {
    let mut styles = Vec::new();
    for family in families {
        let faces: Vec<&FaceInfo> = db
            .faces()
            .filter(|face| face.families.iter().any(|(name, _)| name == family))
            .collect();
        for style in [Style::Italic, Style::Oblique] {
            if faces.iter().any(|face| face.style == style) {
                continue;
            }
            for face in faces.iter().filter(|face| face.style == Style::Normal) {
                let mut copy = (*face).clone();
                copy.style = style;
                styles.push(copy);
            }
        }
    }
    for copy in styles {
        db.push_face_info(copy);
    }
    let mut copies = Vec::new();
    for family in families {
        let faces: Vec<&FaceInfo> = db
            .faces()
            .filter(|face| face.families.iter().any(|(name, _)| name == family))
            .collect();
        for face in &faces {
            let same_kind =
                |other: &&&FaceInfo| other.style == face.style && other.stretch == face.stretch;
            for weight in (100..=900).step_by(100) {
                if faces.iter().filter(same_kind).any(|f| f.weight.0 == weight) {
                    continue;
                }
                let nearest = faces
                    .iter()
                    .filter(same_kind)
                    .min_by_key(|f| (f.weight.0.abs_diff(weight), f.weight.0))
                    .is_some_and(|f| f.id == face.id);
                if nearest {
                    let mut copy = (*face).clone();
                    copy.weight = Weight(weight);
                    copies.push(copy);
                }
            }
        }
    }
    for copy in copies {
        db.push_face_info(copy);
    }
}
