use crate::{
    Bounds, DevicePixels, Font, FontFeatures, FontId, FontMetrics, FontRun, FontStyle, FontWeight,
    GlyphId, LineLayout, Pixels, PlatformTextSystem, Point, RenderGlyphParams, SUBPIXEL_VARIANTS_X,
    SUBPIXEL_VARIANTS_Y, ShapedGlyph, ShapedRun, SharedString, Size, point, size,
};
use anyhow::{Context as _, Ok, Result};
use collections::HashMap;
use cosmic_text::{
    Attrs, AttrsList, CacheKey, Family, Font as CosmicTextFont, FontFeatures as CosmicFontFeatures,
    FontSystem, ShapeBuffer, ShapeLine, SwashCache,
};

use itertools::Itertools;
use parking_lot::RwLock;
use pathfinder_geometry::{
    rect::{RectF, RectI},
    vector::{Vector2F, Vector2I},
};
use smallvec::SmallVec;
use std::{borrow::Cow, sync::Arc};

// Readwyn: the marks of Japanese and Chinese (`READWYN.md`, "The fallbacks of a family").
use crate::text_system::marks::{mark_family, mark_runs};

pub(crate) struct CosmicTextSystem(RwLock<CosmicTextSystemState>);

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct FontKey {
    family: SharedString,
    features: FontFeatures,
}

impl FontKey {
    fn new(family: SharedString, features: FontFeatures) -> Self {
        Self { family, features }
    }
}

struct CosmicTextSystemState {
    swash_cache: SwashCache,
    font_system: FontSystem,
    scratch: ShapeBuffer,
    /// Contains all already loaded fonts, including all faces. Indexed by `FontId`.
    loaded_fonts: Vec<LoadedFont>,
    /// Caches the `FontId`s associated with a specific family to avoid iterating the font database
    /// for every font face in a family.
    font_ids_by_family_cache: HashMap<FontKey, SmallVec<[FontId; 4]>>,
    /// Readwyn: the fallback families of `set_fallbacks`, which take a face of each weight
    /// and each style (`fill_fallback_faces`).
    fallback_families: &'static [&'static str],
    /// Readwyn: the family of the dash and the quotation marks of Japanese and Chinese
    /// ("——", "在“详细信息”中"), in these languages the first family of the fallbacks
    /// (`mark_runs`).
    mark_family: Option<&'static str>,
    /// Readwyn: the family that draws a letter in place of a face (`family_of_letter`), by
    /// the letter and the id of the face. `set_fallbacks` and `add_fonts` clear it.
    letter_families: HashMap<(char, cosmic_text::fontdb::ID), Option<&'static str>>,
}

struct LoadedFont {
    font: Arc<CosmicTextFont>,
    features: CosmicFontFeatures,
    is_known_emoji_font: bool,
}

impl CosmicTextSystem {
    pub(crate) fn new() -> Self {
        // todo(linux) make font loading non-blocking
        let mut font_system = FontSystem::new();

        Self(RwLock::new(CosmicTextSystemState {
            font_system,
            swash_cache: SwashCache::new(),
            scratch: ShapeBuffer::default(),
            loaded_fonts: Vec::new(),
            font_ids_by_family_cache: HashMap::default(),
            fallback_families: &[],
            mark_family: None,
            letter_families: HashMap::default(),
        }))
    }
}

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

impl cosmic_text::Fallback for ReadwynFallback {
    fn common_fallback(&self) -> &[&'static str] {
        self.common
    }

    fn forbidden_fallback(&self) -> &[&'static str] {
        cosmic_text::PlatformFallback.forbidden_fallback()
    }

    fn script_fallback(&self, script: unicode_script::Script, locale: &str) -> &[&'static str] {
        let mut scripts = self.scripts.lock();
        scripts.entry(script).or_insert_with(|| {
            let platform = cosmic_text::PlatformFallback.script_fallback(script, locale);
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
    use cosmic_text::Fallback as _;
    let platform = cosmic_text::PlatformFallback.common_fallback();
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

impl Default for CosmicTextSystem {
    fn default() -> Self {
        Self::new()
    }
}

impl PlatformTextSystem for CosmicTextSystem {
    fn add_fonts(&self, fonts: Vec<Cow<'static, [u8]>>) -> Result<()> {
        let mut state = self.0.write();
        state.add_fonts(fonts)?;
        // Readwyn: a face of a fallback family that comes after `set_fallbacks`.
        state.fill_fallback_faces();
        state.letter_families.clear();
        Ok(())
    }

    /// Readwyn: cosmic-text has one list of fallbacks for all fonts, fixed when its font
    /// system is made. A new list makes the font system again with the same database, and
    /// loads each family again: the new font ids make each text lay out again.
    fn set_fallbacks(&self, families: &[String], locale: &str) {
        let mut state = self.0.write();
        let families: &'static [&'static str] = Box::leak(
            families
                .iter()
                .map(|family| &*Box::leak(family.clone().into_boxed_str()))
                .collect::<Vec<&'static str>>()
                .into_boxed_slice(),
        );
        let empty = FontSystem::new_with_locale_and_db(
            locale.to_owned(),
            cosmic_text::fontdb::Database::new(),
        );
        let (_, db) = std::mem::replace(&mut state.font_system, empty).into_locale_and_db();
        state.font_system = FontSystem::new_with_locale_and_db_and_fallback(
            locale.to_owned(),
            db,
            ReadwynFallback {
                families,
                common: common_fallbacks(families, locale),
                scripts: parking_lot::Mutex::default(),
            },
        );
        state.font_ids_by_family_cache.clear();
        state.fallback_families = families;
        state.mark_family = mark_family(families, locale).copied();
        state.letter_families.clear();
        state.fill_fallback_faces();
    }

    fn all_font_names(&self) -> Vec<String> {
        let mut result = self
            .0
            .read()
            .font_system
            .db()
            .faces()
            .filter_map(|face| face.families.first().map(|family| family.0.clone()))
            .collect_vec();
        result.sort();
        result.dedup();
        result
    }

    fn font_id(&self, font: &Font) -> Result<FontId> {
        // todo(linux): Do we need to use CosmicText's Font APIs? Can we consolidate this to use font_kit?
        let mut state = self.0.write();
        let key = FontKey::new(font.family.clone(), font.features.clone());
        let candidates = if let Some(font_ids) = state.font_ids_by_family_cache.get(&key) {
            font_ids.as_slice()
        } else {
            let font_ids = state.load_family(&font.family, &font.features)?;
            state.font_ids_by_family_cache.insert(key.clone(), font_ids);
            state.font_ids_by_family_cache[&key].as_ref()
        };

        // todo(linux) ideally we would make fontdb's `find_best_match` pub instead of using font-kit here
        let candidate_properties = candidates
            .iter()
            .map(|font_id| {
                let database_id = state.loaded_font(*font_id).font.id();
                let face_info = state.font_system.db().face(database_id).expect("");
                face_info_into_properties(face_info)
            })
            .collect::<SmallVec<[_; 4]>>();

        let ix =
            font_kit::matching::find_best_match(&candidate_properties, &font_into_properties(font))
                .context("requested font family contains no font matching the other parameters")?;

        Ok(candidates[ix])
    }

    fn font_metrics(&self, font_id: FontId) -> FontMetrics {
        let metrics = self
            .0
            .read()
            .loaded_font(font_id)
            .font
            .as_swash()
            .metrics(&[]);

        FontMetrics {
            units_per_em: metrics.units_per_em as u32,
            ascent: metrics.ascent,
            descent: -metrics.descent, // todo(linux) confirm this is correct
            line_gap: metrics.leading,
            underline_position: metrics.underline_offset,
            underline_thickness: metrics.stroke_size,
            cap_height: metrics.cap_height,
            x_height: metrics.x_height,
            // todo(linux): Compute this correctly
            bounding_box: Bounds {
                origin: point(0.0, 0.0),
                size: size(metrics.max_width, metrics.ascent + metrics.descent),
            },
        }
    }

    fn typographic_bounds(&self, font_id: FontId, glyph_id: GlyphId) -> Result<Bounds<f32>> {
        let lock = self.0.read();
        let glyph_metrics = lock.loaded_font(font_id).font.as_swash().glyph_metrics(&[]);
        let glyph_id = glyph_id.0 as u16;
        // todo(linux): Compute this correctly
        // see https://github.com/servo/font-kit/blob/master/src/loaders/freetype.rs#L614-L620
        Ok(Bounds {
            origin: point(0.0, 0.0),
            size: size(
                glyph_metrics.advance_width(glyph_id),
                glyph_metrics.advance_height(glyph_id),
            ),
        })
    }

    fn advance(&self, font_id: FontId, glyph_id: GlyphId) -> Result<Size<f32>> {
        self.0.read().advance(font_id, glyph_id)
    }

    fn glyph_for_char(&self, font_id: FontId, ch: char) -> Option<GlyphId> {
        self.0.read().glyph_for_char(font_id, ch)
    }

    fn glyph_raster_bounds(&self, params: &RenderGlyphParams) -> Result<Bounds<DevicePixels>> {
        self.0.write().raster_bounds(params)
    }

    fn rasterize_glyph(
        &self,
        params: &RenderGlyphParams,
        raster_bounds: Bounds<DevicePixels>,
    ) -> Result<(Size<DevicePixels>, Vec<u8>)> {
        self.0.write().rasterize_glyph(params, raster_bounds)
    }

    fn layout_line(&self, text: &str, font_size: Pixels, runs: &[FontRun]) -> LineLayout {
        self.0.write().layout_line(text, font_size, runs)
    }
}

impl CosmicTextSystemState {
    fn loaded_font(&self, font_id: FontId) -> &LoadedFont {
        &self.loaded_fonts[font_id.0]
    }

    #[profiling::function]
    fn add_fonts(&mut self, fonts: Vec<Cow<'static, [u8]>>) -> Result<()> {
        let db = self.font_system.db_mut();
        for bytes in fonts {
            match bytes {
                Cow::Borrowed(embedded_font) => {
                    db.load_font_data(embedded_font.to_vec());
                }
                Cow::Owned(bytes) => {
                    db.load_font_data(bytes);
                }
            }
        }
        Ok(())
    }

    #[profiling::function]
    fn load_family(
        &mut self,
        name: &str,
        features: &FontFeatures,
    ) -> Result<SmallVec<[FontId; 4]>> {
        // TODO: Determine the proper system UI font.
        let name = crate::text_system::font_name_with_fallbacks(name, "IBM Plex Sans");

        let families = self
            .font_system
            .db()
            .faces()
            .filter(|face| face.families.iter().any(|family| *name == family.0))
            .map(|face| (face.id, face.post_script_name.clone()))
            .collect::<SmallVec<[_; 4]>>();

        let mut loaded_font_ids = SmallVec::new();
        for (font_id, postscript_name) in families {
            let font = self
                .font_system
                .get_font(font_id)
                .context("Could not load font")?;

            // HACK: To let the storybook run and render Windows caption icons. We should actually do better font fallback.
            let allowed_bad_font_names = [
                "SegoeFluentIcons", // NOTE: Segoe fluent icons postscript name is inconsistent
                "Segoe Fluent Icons",
            ];

            if font.as_swash().charmap().map('m') == 0
                && !allowed_bad_font_names.contains(&postscript_name.as_str())
            {
                self.font_system.db_mut().remove_face(font.id());
                continue;
            };

            let font_id = FontId(self.loaded_fonts.len());
            loaded_font_ids.push(font_id);
            self.loaded_fonts.push(LoadedFont {
                font,
                features: features.try_into()?,
                is_known_emoji_font: check_is_known_emoji_font(&postscript_name),
            });
        }

        Ok(loaded_font_ids)
    }

    /// Readwyn: the byte ranges of `text[range]` (one font run in the font `font_id`) whose
    /// letters are of another script than the first letter of their word, each with the
    /// family that draws them. cosmic-text shapes the part between two places of a line
    /// break as one word, and rustybuzz shapes a word in the script of its first letter
    /// (`guess_segment_properties`). A word that joins a Latin word and a Tamil word with a
    /// no-break space ("Readwyn\u{a0}→\u{a0}சாதனம்" of the sync in Tamil) thus shaped
    /// the Tamil letters as Latin text: "ம்" lost its form, and Noto Sans Tamil SemiBold
    /// drew "சாதனம்" as "சதனம்". cosmic-text shapes a span of another family in a run of
    /// its own, in the script of its own letters. The family of the span is the family
    /// that cosmic-text takes for these letters anyway: the first family of the fallbacks
    /// of the script with a face of the weight, the style, and the stretch of the font that
    /// has the first letter. A letter that the font has keeps the font and its word.
    ///
    /// A range holds the letters of one script and the marks of no script after them
    /// (`Script::Inherited`). Japanese, Chinese, and Korean count as one script, so that a
    /// Japanese word of Han letters and kana shapes as before. Their letters get no range:
    /// they have no forms that depend on the script, and in a range of their own the "、"
    /// or "。" after them shaped apart and moved about 1 px to the right ("Kobo独自の形式です。").
    /// The word of a letter starts after a space that breaks (not U+00A0, U+202F, U+2007)
    /// and after a range of its own: a no-break space joins its neighbours into one word. Han
    /// letters, kana, Bopomofo, and Hangul get no range. The test is
    /// `readwyn_a_han_letter_after_a_latin_word_keeps_its_word`. macOS and Windows do not
    /// have this change.
    fn script_runs(
        &mut self,
        text: &str,
        range: std::ops::Range<usize>,
        font_id: FontId,
    ) -> Vec<(std::ops::Range<usize>, &'static str)> {
        use unicode_script::{Script, UnicodeScript as _};
        let script_of = |c: char| match c.script() {
            Script::Common | Script::Inherited | Script::Unknown => None,
            Script::Han
            | Script::Hiragana
            | Script::Katakana
            | Script::Bopomofo
            | Script::Hangul => Some(Script::Han),
            script => Some(script),
        };
        let mut runs = Vec::new();
        let mut first: Option<Script> = None;
        let mut chars = text[range.clone()]
            .char_indices()
            .map(|(at, c)| (range.start + at, c))
            .peekable();
        while let Some((at, c)) = chars.next() {
            if c.is_whitespace() && !matches!(c, '\u{a0}' | '\u{202f}' | '\u{2007}') {
                first = None;
                continue;
            }
            let Some(script) = script_of(c) else {
                continue;
            };
            let Some(word) = first else {
                first = Some(script);
                continue;
            };
            if script == word || script == Script::Han {
                continue;
            }
            let mut end = at + c.len_utf8();
            while let Some(&(next, d)) = chars.peek() {
                if script_of(d) != Some(script) && d.script() != Script::Inherited {
                    break;
                }
                end = next + d.len_utf8();
                chars.next();
            }
            if let Some(family) = self.family_of_letter(c, font_id) {
                runs.push((at..end, family));
                first = None;
            }
        }
        runs
    }

    /// Readwyn: the family that draws `c` in place of the font `font_id` (`script_runs`):
    /// `None` if the font has the letter, or if no family of the fallbacks of its script
    /// has it in a face of the weight, the style, and the stretch of the font.
    fn family_of_letter(&mut self, c: char, font_id: FontId) -> Option<&'static str> {
        let font = self.loaded_fonts[font_id.0].font.clone();
        if let Some(&family) = self.letter_families.get(&(c, font.id())) {
            return family;
        }
        let family = self.find_family_of_letter(c, &font);
        self.letter_families.insert((c, font.id()), family);
        family
    }

    fn find_family_of_letter(&mut self, c: char, font: &CosmicTextFont) -> Option<&'static str> {
        use cosmic_text::Fallback as _;
        use unicode_script::UnicodeScript as _;
        if font.as_swash().charmap().map(c) != 0 {
            return None;
        }
        let face = self.font_system.db().face(font.id())?;
        let (weight, style, stretch) = (face.weight, face.style, face.stretch);
        let platform =
            cosmic_text::PlatformFallback.script_fallback(c.script(), self.font_system.locale());
        for &family in self.fallback_families.iter().chain(platform) {
            let ids: Vec<cosmic_text::fontdb::ID> = self
                .font_system
                .db()
                .faces()
                .filter(|face| {
                    face.weight == weight
                        && face.style == style
                        && face.stretch == stretch
                        && face.families.iter().any(|(name, _)| name == family)
                })
                .map(|face| face.id)
                .collect();
            for id in ids {
                if let Some(font) = self.font_system.get_font(id)
                    && font.as_swash().charmap().map(c) != 0
                {
                    return Some(family);
                }
            }
        }
        None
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
    fn fill_fallback_faces(&mut self) {
        use cosmic_text::fontdb::{FaceInfo, Style, Weight};
        let families = self.fallback_families;
        let db = self.font_system.db_mut();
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

    fn advance(&self, font_id: FontId, glyph_id: GlyphId) -> Result<Size<f32>> {
        let glyph_metrics = self.loaded_font(font_id).font.as_swash().glyph_metrics(&[]);
        Ok(Size {
            width: glyph_metrics.advance_width(glyph_id.0 as u16),
            height: glyph_metrics.advance_height(glyph_id.0 as u16),
        })
    }

    fn glyph_for_char(&self, font_id: FontId, ch: char) -> Option<GlyphId> {
        let glyph_id = self.loaded_font(font_id).font.as_swash().charmap().map(ch);
        if glyph_id == 0 {
            None
        } else {
            Some(GlyphId(glyph_id.into()))
        }
    }

    fn raster_bounds(&mut self, params: &RenderGlyphParams) -> Result<Bounds<DevicePixels>> {
        let font = &self.loaded_fonts[params.font_id.0].font;
        let subpixel_shift = point(
            params.subpixel_variant.x as f32 / SUBPIXEL_VARIANTS_X as f32 / params.scale_factor,
            params.subpixel_variant.y as f32 / SUBPIXEL_VARIANTS_Y as f32 / params.scale_factor,
        );
        let image = self
            .swash_cache
            .get_image(
                &mut self.font_system,
                CacheKey::new(
                    font.id(),
                    params.glyph_id.0 as u16,
                    (params.font_size * params.scale_factor).into(),
                    (subpixel_shift.x, subpixel_shift.y.trunc()),
                    cosmic_text::CacheKeyFlags::empty(),
                )
                .0,
            )
            .clone()
            .with_context(|| format!("no image for {params:?} in font {font:?}"))?;
        Ok(Bounds {
            origin: point(image.placement.left.into(), (-image.placement.top).into()),
            size: size(image.placement.width.into(), image.placement.height.into()),
        })
    }

    #[profiling::function]
    fn rasterize_glyph(
        &mut self,
        params: &RenderGlyphParams,
        glyph_bounds: Bounds<DevicePixels>,
    ) -> Result<(Size<DevicePixels>, Vec<u8>)> {
        if glyph_bounds.size.width.0 == 0 || glyph_bounds.size.height.0 == 0 {
            anyhow::bail!("glyph bounds are empty");
        } else {
            let bitmap_size = glyph_bounds.size;
            let font = &self.loaded_fonts[params.font_id.0].font;
            let subpixel_shift = point(
                params.subpixel_variant.x as f32 / SUBPIXEL_VARIANTS_X as f32 / params.scale_factor,
                params.subpixel_variant.y as f32 / SUBPIXEL_VARIANTS_Y as f32 / params.scale_factor,
            );
            let mut image = self
                .swash_cache
                .get_image(
                    &mut self.font_system,
                    CacheKey::new(
                        font.id(),
                        params.glyph_id.0 as u16,
                        (params.font_size * params.scale_factor).into(),
                        (subpixel_shift.x, subpixel_shift.y.trunc()),
                        cosmic_text::CacheKeyFlags::empty(),
                    )
                    .0,
                )
                .clone()
                .with_context(|| format!("no image for {params:?} in font {font:?}"))?;

            if params.is_emoji {
                // Convert from RGBA to BGRA.
                for pixel in image.data.chunks_exact_mut(4) {
                    pixel.swap(0, 2);
                }
            }

            Ok((bitmap_size, image.data))
        }
    }

    /// This is used when cosmic_text has chosen a fallback font instead of using the requested
    /// font, typically to handle some unicode characters. When this happens, `loaded_fonts` may not
    /// yet have an entry for this fallback font, and so one is added.
    ///
    /// Note that callers shouldn't use this `FontId` somewhere that will retrieve the corresponding
    /// `LoadedFont.features`, as it will have an arbitrarily chosen or empty value. The only
    /// current use of this field is for the *input* of `layout_line`, and so it's fine to use
    /// `font_id_for_cosmic_id` when computing the *output* of `layout_line`.
    fn font_id_for_cosmic_id(&mut self, id: cosmic_text::fontdb::ID) -> FontId {
        if let Some(ix) = self
            .loaded_fonts
            .iter()
            .position(|loaded_font| loaded_font.font.id() == id)
        {
            FontId(ix)
        } else {
            let font = self.font_system.get_font(id).unwrap();
            let face = self.font_system.db().face(id).unwrap();

            let font_id = FontId(self.loaded_fonts.len());
            self.loaded_fonts.push(LoadedFont {
                font,
                features: CosmicFontFeatures::new(),
                is_known_emoji_font: check_is_known_emoji_font(&face.post_script_name),
            });

            font_id
        }
    }

    #[profiling::function]
    fn layout_line(&mut self, text: &str, font_size: Pixels, font_runs: &[FontRun]) -> LineLayout {
        let mut attrs_list = AttrsList::new(&Attrs::new());
        let mut offs = 0;
        // Readwyn: the dash, the ellipsis, and the quotation marks of Japanese and Chinese take
        // the font of the language.
        let marks = match self.mark_family {
            Some(_) => mark_runs(text),
            None => Vec::new(),
        };
        for run in font_runs {
            // Readwyn: a letter of another script than the first letter of its word shapes
            // in a run of its own.
            let scripts = self.script_runs(text, offs..(offs + run.len), run.font_id);
            let loaded_font = self.loaded_font(run.font_id);
            let font = self.font_system.db().face(loaded_font.font.id()).unwrap();

            let attrs = Attrs::new()
                .metadata(run.font_id.0)
                .family(Family::Name(&font.families.first().unwrap().0))
                .stretch(font.stretch)
                .style(font.style)
                .weight(font.weight)
                .font_features(loaded_font.features.clone());
            let range = offs..(offs + run.len);
            attrs_list.add_span(range.clone(), &attrs);
            for (script, family) in scripts {
                attrs_list.add_span(script, &attrs.clone().family(Family::Name(family)));
            }
            if let Some(family) = self.mark_family {
                for mark in &marks {
                    let (start, end) = (mark.start.max(range.start), mark.end.min(range.end));
                    if start < end {
                        attrs_list
                            .add_span(start..end, &attrs.clone().family(Family::Name(family)));
                    }
                }
            }
            offs += run.len;
        }

        let line = ShapeLine::new(
            &mut self.font_system,
            text,
            &attrs_list,
            cosmic_text::Shaping::Advanced,
            4,
        );
        let mut layout_lines = Vec::with_capacity(1);
        line.layout_to_buffer(
            &mut self.scratch,
            font_size.0,
            None, // We do our own wrapping
            cosmic_text::Wrap::None,
            None,
            &mut layout_lines,
            None,
        );
        let layout = layout_lines.first().unwrap();

        let mut runs: Vec<ShapedRun> = Vec::new();
        for glyph in &layout.glyphs {
            let mut font_id = FontId(glyph.metadata);
            let mut loaded_font = self.loaded_font(font_id);
            if loaded_font.font.id() != glyph.font_id {
                font_id = self.font_id_for_cosmic_id(glyph.font_id);
                loaded_font = self.loaded_font(font_id);
            }
            let is_emoji = loaded_font.is_known_emoji_font;

            // HACK: Prevent crash caused by variation selectors.
            if glyph.glyph_id == 3 && is_emoji {
                continue;
            }

            let shaped_glyph = ShapedGlyph {
                id: GlyphId(glyph.glyph_id as u32),
                position: point(glyph.x.into(), glyph.y.into()),
                index: glyph.start,
                is_emoji,
            };

            if let Some(last_run) = runs
                .last_mut()
                .filter(|last_run| last_run.font_id == font_id)
            {
                last_run.glyphs.push(shaped_glyph);
            } else {
                runs.push(ShapedRun {
                    font_id,
                    glyphs: vec![shaped_glyph],
                });
            }
        }

        LineLayout {
            font_size,
            width: layout.w.into(),
            ascent: layout.max_ascent.into(),
            descent: layout.max_descent.into(),
            runs,
            len: text.len(),
        }
    }
}

impl TryFrom<&FontFeatures> for CosmicFontFeatures {
    type Error = anyhow::Error;

    fn try_from(features: &FontFeatures) -> Result<Self> {
        let mut result = CosmicFontFeatures::new();
        for feature in features.0.iter() {
            let name_bytes: [u8; 4] = feature
                .0
                .as_bytes()
                .try_into()
                .context("Incorrect feature flag format")?;

            let tag = cosmic_text::FeatureTag::new(&name_bytes);

            result.set(tag, feature.1);
        }
        Ok(result)
    }
}

impl From<RectF> for Bounds<f32> {
    fn from(rect: RectF) -> Self {
        Bounds {
            origin: point(rect.origin_x(), rect.origin_y()),
            size: size(rect.width(), rect.height()),
        }
    }
}

impl From<RectI> for Bounds<DevicePixels> {
    fn from(rect: RectI) -> Self {
        Bounds {
            origin: point(DevicePixels(rect.origin_x()), DevicePixels(rect.origin_y())),
            size: size(DevicePixels(rect.width()), DevicePixels(rect.height())),
        }
    }
}

impl From<Vector2I> for Size<DevicePixels> {
    fn from(value: Vector2I) -> Self {
        size(value.x().into(), value.y().into())
    }
}

impl From<RectI> for Bounds<i32> {
    fn from(rect: RectI) -> Self {
        Bounds {
            origin: point(rect.origin_x(), rect.origin_y()),
            size: size(rect.width(), rect.height()),
        }
    }
}

impl From<Point<u32>> for Vector2I {
    fn from(size: Point<u32>) -> Self {
        Vector2I::new(size.x as i32, size.y as i32)
    }
}

impl From<Vector2F> for Size<f32> {
    fn from(vec: Vector2F) -> Self {
        size(vec.x(), vec.y())
    }
}

impl From<FontWeight> for cosmic_text::Weight {
    fn from(value: FontWeight) -> Self {
        cosmic_text::Weight(value.0 as u16)
    }
}

impl From<FontStyle> for cosmic_text::Style {
    fn from(style: FontStyle) -> Self {
        match style {
            FontStyle::Normal => cosmic_text::Style::Normal,
            FontStyle::Italic => cosmic_text::Style::Italic,
            FontStyle::Oblique => cosmic_text::Style::Oblique,
        }
    }
}

fn font_into_properties(font: &crate::Font) -> font_kit::properties::Properties {
    font_kit::properties::Properties {
        style: match font.style {
            crate::FontStyle::Normal => font_kit::properties::Style::Normal,
            crate::FontStyle::Italic => font_kit::properties::Style::Italic,
            crate::FontStyle::Oblique => font_kit::properties::Style::Oblique,
        },
        weight: font_kit::properties::Weight(font.weight.0),
        stretch: Default::default(),
    }
}

fn face_info_into_properties(
    face_info: &cosmic_text::fontdb::FaceInfo,
) -> font_kit::properties::Properties {
    font_kit::properties::Properties {
        style: match face_info.style {
            cosmic_text::Style::Normal => font_kit::properties::Style::Normal,
            cosmic_text::Style::Italic => font_kit::properties::Style::Italic,
            cosmic_text::Style::Oblique => font_kit::properties::Style::Oblique,
        },
        // both libs use the same values for weight
        weight: font_kit::properties::Weight(face_info.weight.0.into()),
        stretch: match face_info.stretch {
            cosmic_text::Stretch::Condensed => font_kit::properties::Stretch::CONDENSED,
            cosmic_text::Stretch::Expanded => font_kit::properties::Stretch::EXPANDED,
            cosmic_text::Stretch::ExtraCondensed => font_kit::properties::Stretch::EXTRA_CONDENSED,
            cosmic_text::Stretch::ExtraExpanded => font_kit::properties::Stretch::EXTRA_EXPANDED,
            cosmic_text::Stretch::Normal => font_kit::properties::Stretch::NORMAL,
            cosmic_text::Stretch::SemiCondensed => font_kit::properties::Stretch::SEMI_CONDENSED,
            cosmic_text::Stretch::SemiExpanded => font_kit::properties::Stretch::SEMI_EXPANDED,
            cosmic_text::Stretch::UltraCondensed => font_kit::properties::Stretch::ULTRA_CONDENSED,
            cosmic_text::Stretch::UltraExpanded => font_kit::properties::Stretch::ULTRA_EXPANDED,
        },
    }
}

fn check_is_known_emoji_font(postscript_name: &str) -> bool {
    // TODO: Include other common emoji fonts
    postscript_name == "NotoColorEmoji"
}

#[cfg(test)]
mod readwyn_fallback_tests {
    use super::*;
    use crate::px;

    /// The small font of the names of the Tamil language of Readwyn: weight 400 only.
    static NAMES: &[u8] =
        include_bytes!("../../../../../crates/ryn-ui/assets/fonts/script-names/tamil.ttf");
    static GEIST: [&[u8]; 3] = [
        include_bytes!("../../../../../crates/ryn-ui/assets/fonts/Geist-Regular.ttf"),
        include_bytes!("../../../../../crates/ryn-ui/assets/fonts/Geist-Medium.ttf"),
        include_bytes!("../../../../../crates/ryn-ui/assets/fonts/Geist-SemiBold.ttf"),
    ];

    /// The family of the face of each glyph of `text`, in Geist of `weight`.
    fn families_of_glyphs(
        system: &CosmicTextSystem,
        text: &str,
        weight: FontWeight,
    ) -> Vec<String> {
        families_of_glyphs_in(system, text, weight, FontStyle::Normal)
    }

    /// The family of the face of each glyph of `text`, in Geist of `weight` and `style`.
    fn families_of_glyphs_in(
        system: &CosmicTextSystem,
        text: &str,
        weight: FontWeight,
        style: FontStyle,
    ) -> Vec<String> {
        let font = Font {
            family: "Geist".into(),
            features: FontFeatures::default(),
            fallbacks: None,
            weight,
            style,
        };
        let font_id = system.font_id(&font).unwrap();
        let layout = system.layout_line(
            text,
            px(18.),
            &[FontRun {
                font_id,
                len: text.len(),
            }],
        );
        let state = system.0.read();
        layout
            .runs
            .iter()
            .flat_map(|run| {
                let id = state.loaded_font(run.font_id).font.id();
                let family = state.font_system.db().face(id).unwrap().families[0]
                    .0
                    .clone();
                run.glyphs.iter().map(move |_| family.clone())
            })
            .collect()
    }

    /// Readwyn: a Tamil text of weight 500 takes the family of the fallbacks, which has
    /// only weight 400, not another font with Tamil letters (`fill_fallback_faces`). The
    /// other font here is a copy of the same font under another family, of weight 500:
    /// cosmic-text took it for the text of weight 500 and 600 before the change.
    /// A text system with an empty font database, `fonts` in it, and the locale `locale`.
    fn system_with(fonts: &[&'static [u8]], locale: &str) -> CosmicTextSystem {
        let system = CosmicTextSystem(RwLock::new(CosmicTextSystemState {
            font_system: FontSystem::new_with_locale_and_db(
                locale.into(),
                cosmic_text::fontdb::Database::new(),
            ),
            swash_cache: SwashCache::new(),
            scratch: ShapeBuffer::default(),
            loaded_fonts: Vec::new(),
            font_ids_by_family_cache: HashMap::default(),
            fallback_families: &[],
            mark_family: None,
            letter_families: HashMap::default(),
        }));
        system
            .add_fonts(fonts.iter().map(|data| Cow::Borrowed(*data)).collect())
            .unwrap();
        system
    }

    #[test]
    fn readwyn_a_fallback_family_serves_each_weight() {
        let system = system_with(&[GEIST[0], GEIST[1], GEIST[2], NAMES], "ta");
        {
            let mut state = system.0.write();
            let db = state.font_system.db_mut();
            let mut other = db
                .faces()
                .find(|face| face.families[0].0 == "Readwyn Names Tamil")
                .unwrap()
                .clone();
            other.families = vec![("Other Tamil".into(), other.families[0].1)];
            other.weight = cosmic_text::fontdb::Weight(500);
            db.push_face_info(other);
        }
        system.set_fallbacks(&["Readwyn Names Tamil".to_owned()], "ta");
        for weight in [FontWeight::NORMAL, FontWeight::MEDIUM, FontWeight::SEMIBOLD] {
            let families = families_of_glyphs(&system, "“தேடல்”", weight);
            assert_eq!(
                families,
                [
                    "Geist",
                    "Readwyn Names Tamil",
                    "Readwyn Names Tamil",
                    "Readwyn Names Tamil",
                    "Readwyn Names Tamil",
                    "Geist"
                ],
                "{weight:?}"
            );
        }
    }

    /// The small fonts of the names of the Japanese and the Traditional Chinese languages of
    /// Readwyn. Both have "。", in the form of their language.
    static NAMES_JAPANESE: &[u8] =
        include_bytes!("../../../../../crates/ryn-ui/assets/fonts/script-names/japanese.ttf");
    static NAMES_TRADITIONAL: &[u8] = include_bytes!(
        "../../../../../crates/ryn-ui/assets/fonts/script-names/traditional-chinese.ttf"
    );
    static GEIST_ITALIC: &[u8] =
        include_bytes!("../../../../../crates/ryn-ui/assets/fonts/Geist-Italic.ttf");

    /// The Chinese text system of the app: Traditional Chinese first, then Japanese. The
    /// Japanese font is in the database first, so cosmic-text found it first among all the
    /// fonts of the database.
    fn traditional_chinese_system() -> CosmicTextSystem {
        let system = system_with(
            &[GEIST[0], GEIST_ITALIC, NAMES_JAPANESE, NAMES_TRADITIONAL],
            "zh-TW",
        );
        system.set_fallbacks(
            &[
                "Readwyn Names Traditional Chinese".to_owned(),
                "Readwyn Names Japanese".to_owned(),
            ],
            "zh-TW",
        );
        system
    }

    /// Readwyn: a mark of no script right after a Latin word ("Kindle。") takes the font of
    /// the language of the app, as it does after a Han character. cosmic-text shapes
    /// "Kindle。" as one word without a script, and before the change it took the first font
    /// of the database that had "。": the Japanese form, low at the left of its cell
    /// (`READWYN.md`, "The fallbacks of a family").
    #[test]
    fn readwyn_a_mark_after_a_latin_word_takes_the_font_of_the_language() {
        let system = traditional_chinese_system();
        let families = families_of_glyphs(&system, "Kindle。", FontWeight::NORMAL);
        let mut expected = vec!["Geist"; 6];
        expected.push("Readwyn Names Traditional Chinese");
        assert_eq!(families, expected);
    }

    /// Readwyn: the dash of Chinese ("——") takes the font of the language of the app, whose
    /// em dash fills its cell: the two dashes make one line. A single dash, and the dash in
    /// another language, keep the font of the text (`READWYN.md`, "The fallbacks of a
    /// family"). The font of the language here is a copy of Geist under another family.
    #[test]
    fn readwyn_the_dash_of_chinese_takes_the_font_of_the_language() {
        for (locale, dash) in [("zh-TW", "Chinese Dashes"), ("en", "Geist")] {
            let system = system_with(&[GEIST[0]], locale);
            {
                let mut state = system.0.write();
                let db = state.font_system.db_mut();
                let mut other = db.faces().next().unwrap().clone();
                other.families = vec![("Chinese Dashes".into(), other.families[0].1)];
                db.push_face_info(other);
            }
            system.set_fallbacks(&["Chinese Dashes".to_owned()], locale);
            let families = families_of_glyphs(&system, "a——b—c", FontWeight::NORMAL);
            assert_eq!(
                families,
                ["Geist", dash, dash, "Geist", "Geist", "Geist"],
                "{locale}"
            );
        }
    }

    /// Readwyn: a quotation mark of Chinese ("在“详细信息”中") takes the font of the language
    /// of the app if a Han character or a mark of Chinese stands next to it, outside or
    /// inside, and the other mark of its pair takes it too. A quotation mark between Latin
    /// words, an apostrophe, and a quotation mark in another language keep the font of the
    /// text (`READWYN.md`, "The fallbacks of a family"). The font of the language here is a
    /// copy of Geist under another family.
    #[test]
    fn readwyn_the_quotation_marks_of_chinese_take_the_font_of_the_language() {
        let text = "在“ab”中 x“cd”y “ef”在 it’s ‘g’书 《“h”》";
        let chinese = [
            true, true, false, false, true, true, false, true, true, true, true,
        ];
        for locale in ["zh-CN", "ja", "en"] {
            let system = system_with(&[GEIST[0]], locale);
            {
                let mut state = system.0.write();
                let db = state.font_system.db_mut();
                let mut other = db.faces().next().unwrap().clone();
                other.families = vec![("Chinese Marks".into(), other.families[0].1)];
                db.push_face_info(other);
            }
            system.set_fallbacks(&["Chinese Marks".to_owned()], locale);
            let families = families_of_glyphs(&system, text, FontWeight::NORMAL);
            assert_eq!(families.len(), text.chars().count(), "{locale}");
            let marks: Vec<&str> = text
                .chars()
                .zip(&families)
                .filter(|(c, _)| matches!(c, '‘' | '’' | '“' | '”'))
                .map(|(_, family)| family.as_str())
                .collect();
            let expected: Vec<&str> = chinese
                .iter()
                .map(|&chinese| match chinese && locale != "en" {
                    true => "Chinese Marks",
                    false => "Geist",
                })
                .collect();
            assert_eq!(marks, expected, "{locale}");
        }
    }

    /// Readwyn: the ellipsis of Chinese ("⋯", U+22EF) takes the font of the language of the
    /// app in a span of its own, also right after a Latin word ("忘記 Sid's iMac⋯"). Before
    /// the change, cosmic-text shaped "iMac⋯" as one run with the script Latin, and Noto Sans
    /// CJK TC drew its proportional "⋯" on the baseline; after a Han character it drew the
    /// "⋯" of the language in the middle of the line. In another language the mark keeps
    /// the font of the text (`READWYN.md`, "The fallbacks of a family"). The font of the
    /// language here is a copy of Geist under another family.
    #[test]
    fn readwyn_the_ellipsis_of_chinese_takes_the_font_of_the_language() {
        let text = "iMac\u{22EF} 置\u{22EF} \u{22EF}";
        for locale in ["zh-TW", "zh-CN", "ja", "en"] {
            let system = system_with(&[GEIST[0]], locale);
            {
                let mut state = system.0.write();
                let db = state.font_system.db_mut();
                let mut other = db.faces().next().unwrap().clone();
                other.families = vec![("Chinese Marks".into(), other.families[0].1)];
                db.push_face_info(other);
            }
            system.set_fallbacks(&["Chinese Marks".to_owned()], locale);
            let families = families_of_glyphs(&system, text, FontWeight::NORMAL);
            assert_eq!(families.len(), text.chars().count(), "{locale}");
            let marks: Vec<&str> = text
                .chars()
                .zip(&families)
                .filter(|(c, _)| *c == '\u{22EF}')
                .map(|(_, family)| family.as_str())
                .collect();
            let expected = match locale {
                "en" => "Geist",
                _ => "Chinese Marks",
            };
            assert_eq!(marks, [expected; 3], "{locale}");
            assert_eq!(families[0], "Geist", "{locale}");
        }
    }

    /// The glyph ids of `text` in Geist of `weight` that the family `family` draws.
    fn glyphs_in_family(
        system: &CosmicTextSystem,
        text: &str,
        weight: FontWeight,
        family: &str,
    ) -> Vec<u32> {
        let font = Font {
            family: "Geist".into(),
            features: FontFeatures::default(),
            fallbacks: None,
            weight,
            style: FontStyle::Normal,
        };
        let font_id = system.font_id(&font).unwrap();
        let layout = system.layout_line(
            text,
            px(18.),
            &[FontRun {
                font_id,
                len: text.len(),
            }],
        );
        let state = system.0.read();
        layout
            .runs
            .iter()
            .filter(|run| {
                let id = state.loaded_font(run.font_id).font.id();
                state.font_system.db().face(id).unwrap().families[0].0 == family
            })
            .flat_map(|run| run.glyphs.iter().map(|glyph| glyph.id.0))
            .collect()
    }

    /// Readwyn: a Tamil word after a Latin word and a no-break space ("Readwyn → சாதனம்" of
    /// the sync in Tamil) shapes as Tamil. cosmic-text shapes the part between two places
    /// of a line break as one word, and rustybuzz shaped it in the script of its first
    /// letter, Latin: the Tamil letters lost their forms, and in Noto Sans Tamil SemiBold
    /// "சாதனம்" drew as "சதனம்". The Tamil letters now take a span of their own
    /// (`script_runs`), and draw as the same word alone does.
    #[test]
    fn readwyn_a_tamil_word_after_a_latin_word_shapes_as_tamil() {
        let system = system_with(&[GEIST[0], GEIST[1], GEIST[2], NAMES], "ta");
        system.set_fallbacks(&["Readwyn Names Tamil".to_owned()], "ta");
        let tamil = "Readwyn Names Tamil";
        for weight in [FontWeight::NORMAL, FontWeight::SEMIBOLD] {
            for (before, word) in [
                (
                    "Readwyn\u{a0}\u{2192}\u{a0}",
                    "\u{b9a}\u{bbe}\u{ba4}\u{ba9}\u{bae}\u{bcd}",
                ),
                ("Kobo\u{a0}", "\u{b9f}\u{bc8}\u{b9f}\u{bcd}\u{b9f}\u{bc1}"),
                ("Kobo", "\u{b9f}\u{bc8}\u{b9f}\u{bcd}\u{b9f}\u{bc1}"),
            ] {
                let alone = glyphs_in_family(&system, word, weight, tamil);
                let joined = glyphs_in_family(&system, &format!("{before}{word}"), weight, tamil);
                assert_eq!(joined, alone, "{before}{word} {weight:?}");
            }
        }
    }

    /// Readwyn: a Han letter after a Latin word keeps its word (`script_runs`). In a span of
    /// its own, the "。" after it shaped apart and moved about 1 px to the right of its place
    /// in a text of Han letters only.
    #[test]
    fn readwyn_a_han_letter_after_a_latin_word_keeps_its_word() {
        let system = traditional_chinese_system();
        let font_id = system
            .font_id(&Font {
                family: "Geist".into(),
                features: FontFeatures::default(),
                fallbacks: None,
                weight: FontWeight::NORMAL,
                style: FontStyle::Normal,
            })
            .unwrap();
        let text = "iMac\u{4e2d}\u{6587}\u{3002}";
        let runs = system.0.write().script_runs(text, 0..text.len(), font_id);
        assert_eq!(runs, Vec::new());
    }

    /// Readwyn: an italic text draws a mark of Chinese in the upright face of the fallback,
    /// which has no italic face. cosmic-text takes a fallback only in a face of the style of
    /// the text, so the italic quote of the stats drew "「" and "」" as empty boxes
    /// (`READWYN.md`, "The fallbacks of a family").
    #[test]
    fn readwyn_a_fallback_family_serves_an_italic_text() {
        let system = traditional_chinese_system();
        let families =
            families_of_glyphs_in(&system, "Kindle。", FontWeight::NORMAL, FontStyle::Italic);
        let mut expected = vec!["Geist"; 6];
        expected.push("Readwyn Names Traditional Chinese");
        assert_eq!(families, expected);
    }
}
