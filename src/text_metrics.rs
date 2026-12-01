use fontdb::{Database, Family, ID, Query, Stretch, Style, Weight};
use once_cell::sync::Lazy;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use ttf_parser::{Face, GlyphId};

use crate::unicode_width::{Cluster, consume_cluster, is_cjk_wide_char};

static TEXT_MEASURER: Lazy<Mutex<TextMeasurer>> = Lazy::new(|| Mutex::new(TextMeasurer::new()));
const FONT_CACHE_VERSION: &str = "v3-font-file-bytes";

pub(crate) fn load_font_file(path: &Path) -> anyhow::Result<()> {
    let bytes = fs::read(path)
        .map_err(|err| anyhow::anyhow!("failed to read font file '{}': {err}", path.display()))?;
    let mut guard = TEXT_MEASURER.lock().map_err(|_| {
        anyhow::anyhow!(
            "failed to lock text metrics while loading '{}'",
            path.display()
        )
    })?;
    guard
        .load_font_data(bytes)
        .map_err(|err| anyhow::anyhow!("failed to load font file '{}': {err}", path.display()))?;
    Ok(())
}

pub fn measure_text_width(text: &str, font_size: f32, font_family: &str) -> Option<f32> {
    if text.is_empty() || font_size <= 0.0 {
        return Some(0.0);
    }
    let mut guard = TEXT_MEASURER.lock().ok()?;
    guard.measure(text, font_size, font_family)
}

pub fn average_char_width(font_family: &str, font_size: f32) -> Option<f32> {
    if font_size <= 0.0 {
        return None;
    }
    let sample = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";
    let width = measure_text_width(sample, font_size, font_family)?;
    let count = sample.chars().count().max(1) as f32;
    Some(width / count)
}

#[derive(Clone, Copy)]
struct SuppliedFont {
    id: ID,
    digest: u64,
}

struct TextMeasurer {
    db: Database,
    loaded_system_fonts: bool,
    supplied_families: HashMap<String, SuppliedFont>,
    warned_families: HashSet<String>,
    cache: HashMap<String, Option<FontFace>>,
}

impl TextMeasurer {
    fn new() -> Self {
        let db = Database::new();
        Self {
            db,
            loaded_system_fonts: false,
            supplied_families: HashMap::new(),
            warned_families: HashSet::new(),
            cache: HashMap::new(),
        }
    }

    fn load_font_data(&mut self, data: Vec<u8>) -> Result<usize, String> {
        let existing: HashSet<ID> = self.db.faces().map(|face| face.id).collect();
        let digest = font_digest(&data);
        self.db.load_font_data(data);
        let loaded: Vec<(ID, Vec<String>)> = self
            .db
            .faces()
            .filter(|face| !existing.contains(&face.id))
            .map(|face| {
                (
                    face.id,
                    face.families
                        .iter()
                        .map(|(family, _)| family.clone())
                        .collect(),
                )
            })
            .collect();
        if loaded.is_empty() {
            return Err("no valid font faces found (invalid font or missing family name)".into());
        }

        for (id, families) in &loaded {
            for family in families {
                self.supplied_families
                    .entry(family.to_ascii_lowercase())
                    .or_insert(SuppliedFont { id: *id, digest });
            }
        }
        self.cache.clear();
        self.warned_families.clear();
        Ok(loaded.len())
    }

    fn cache_key(&self, font_family: &str) -> String {
        let family_key = normalize_family_key(font_family);
        if let Some(supplied) = self.supplied_face(font_family) {
            format!("{family_key}:font-{:016x}", supplied.digest)
        } else {
            family_key
        }
    }

    fn supplied_face(&self, font_family: &str) -> Option<SuppliedFont> {
        font_family
            .split(',')
            .map(|part| part.trim().trim_matches('"').trim_matches('\''))
            .filter(|part| !part.is_empty())
            .find_map(|family| {
                self.supplied_families
                    .get(&family.to_ascii_lowercase())
                    .copied()
            })
    }

    fn measure(&mut self, text: &str, font_size: f32, font_family: &str) -> Option<f32> {
        let family_key = self.cache_key(font_family);
        let face = if self.cache.contains_key(&family_key) {
            self.cache
                .get_mut(&family_key)
                .and_then(|face| face.as_mut())
        } else {
            let face = self.load_face(font_family, &family_key);
            if face.is_none() && self.warned_families.insert(family_key.clone()) {
                eprintln!(
                    "warning: no font face matched '{font_family}'; text metrics will be approximate"
                );
            }
            self.cache.insert(family_key.clone(), face);
            self.cache
                .get_mut(&family_key)
                .and_then(|face| face.as_mut())
        }?;
        let normalized = text.replace('\t', "    ");
        face.measure_width(&normalized, font_size)
    }

    fn load_face(&mut self, font_family: &str, family_key: &str) -> Option<FontFace> {
        if self.supplied_families.is_empty()
            && let Some(face) = load_cached_face(family_key)
        {
            return Some(face);
        }
        if !self.loaded_system_fonts {
            self.db.load_system_fonts();
            self.loaded_system_fonts = true;
        }
        #[derive(Clone, Copy)]
        enum FamilyToken {
            Generic(fontdb::Family<'static>),
            Name(usize),
        }

        let mut names: Vec<String> = Vec::new();
        let mut order: Vec<FamilyToken> = Vec::new();
        for part in font_family.split(',') {
            let raw = part.trim().trim_matches('"').trim_matches('\'');
            if raw.is_empty() {
                continue;
            }
            let lower = raw.to_ascii_lowercase();
            match lower.as_str() {
                "serif" => order.push(FamilyToken::Generic(Family::Serif)),
                "sans-serif" => order.push(FamilyToken::Generic(Family::SansSerif)),
                "monospace" => order.push(FamilyToken::Generic(Family::Monospace)),
                "cursive" => order.push(FamilyToken::Generic(Family::Cursive)),
                "fantasy" => order.push(FamilyToken::Generic(Family::Fantasy)),
                "system-ui" | "-apple-system" | "ui-sans-serif" => {
                    order.push(FamilyToken::Generic(Family::SansSerif))
                }
                "ui-monospace" => order.push(FamilyToken::Generic(Family::Monospace)),
                _ => {
                    let idx = names.len();
                    names.push(
                        canonical_family_name(&self.db, raw).unwrap_or_else(|| raw.to_string()),
                    );
                    order.push(FamilyToken::Name(idx));
                }
            }
        }
        if order.is_empty() {
            order.push(FamilyToken::Generic(Family::SansSerif));
        }

        let mut id = None;
        for token in order {
            if let FamilyToken::Name(idx) = token
                && let Some(supplied) = self.supplied_families.get(&names[idx].to_ascii_lowercase())
            {
                id = Some(supplied.id);
                break;
            }
            let family = match token {
                FamilyToken::Generic(family) => family,
                FamilyToken::Name(idx) => Family::Name(names[idx].as_str()),
            };
            let query = Query {
                families: &[family],
                weight: Weight::NORMAL,
                stretch: Stretch::Normal,
                style: Style::Normal,
            };
            if let Some(found) = self.db.query(&query) {
                id = Some(found);
                break;
            }
        }
        let id = id?;
        let mut loaded: Option<FontFace> = None;
        self.db.with_face_data(id, |data, index| {
            let bytes = data.to_vec();
            if let Ok(face) = Face::parse(&bytes, index) {
                let units_per_em = face.units_per_em().max(1);
                if let Some((font_path, meta_path)) = cache_paths(family_key)
                    && !font_path.exists()
                {
                    if let Some(parent) = font_path.parent() {
                        let _ = fs::create_dir_all(parent);
                    }
                    let _ = fs::write(&font_path, &bytes);
                    let _ = fs::write(&meta_path, index.to_string());
                }
                loaded = Some(FontFace::new(bytes, index, units_per_em));
            }
        });
        loaded
    }
}

struct FontFace {
    data: Vec<u8>,
    index: u32,
    units_per_em: u16,
    ascii_advances: Option<[u16; 128]>,
    glyph_cache: HashMap<char, Option<u16>>,
    advance_cache: HashMap<u16, u16>,
}

impl FontFace {
    fn new(data: Vec<u8>, index: u32, units_per_em: u16) -> Self {
        let ascii_advances = Face::parse(&data, index).ok().map(|parsed| {
            let mut advances = [0u16; 128];
            for byte in 0u8..=127 {
                let ch = byte as char;
                if let Some(glyph_id) = parsed.glyph_index(ch) {
                    advances[byte as usize] = parsed.glyph_hor_advance(glyph_id).unwrap_or(0);
                }
            }
            advances
        });
        Self {
            data,
            index,
            units_per_em,
            ascii_advances,
            glyph_cache: HashMap::new(),
            advance_cache: HashMap::new(),
        }
    }

    fn measure_width(&mut self, text: &str, font_size: f32) -> Option<f32> {
        let scale = font_size / self.units_per_em as f32;
        let fallback = font_size * 0.56;

        if text.is_ascii()
            && let Some(advances) = &self.ascii_advances
        {
            let mut width = 0.0f32;
            for byte in text.as_bytes() {
                if *byte == b'\n' {
                    continue;
                }
                let advance = advances[*byte as usize];
                if advance == 0 {
                    width += fallback;
                } else {
                    width += advance as f32 * scale;
                }
            }
            return Some(width.max(0.0));
        }

        let face = Face::parse(&self.data, self.index).ok()?;
        let scale = font_size / self.units_per_em as f32;
        let mut width = 0.0f32;
        let chars: Vec<char> = text.chars().collect();
        let mut idx = 0usize;

        while idx < chars.len() {
            let ch = chars[idx];
            if ch == '\n' {
                idx += 1;
                continue;
            }

            // Mirror fallback_text_width grapheme-cluster handling so both
            // measurement paths agree on widths for CJK ideographs, kana,
            // hangul, fullwidth chars, and emoji sequences. The OS will
            // render these via system font fallback (e.g. PingFang on iOS)
            // at roughly 1em even when the loaded face has no glyph for
            // them — using 0.56em here under-measures CJK by ~44%.
            if let Some((kind, new_idx)) = consume_cluster(&chars, idx) {
                width += match kind {
                    Cluster::Wide => font_size,
                    Cluster::ZeroWidth => 0.0,
                };
                idx = new_idx;
                continue;
            }

            let glyph = if let Some(cached) = self.glyph_cache.get(&ch) {
                *cached
            } else {
                let glyph = face.glyph_index(ch).map(|id| id.0);
                self.glyph_cache.insert(ch, glyph);
                glyph
            };

            if let Some(glyph_id) = glyph {
                let advance = if let Some(value) = self.advance_cache.get(&glyph_id) {
                    *value
                } else {
                    let value = face.glyph_hor_advance(GlyphId(glyph_id)).unwrap_or(0);
                    self.advance_cache.insert(glyph_id, value);
                    value
                };
                width += advance as f32 * scale;
            } else if is_cjk_wide_char(ch) {
                width += font_size;
            } else {
                width += fallback;
            }
            idx += 1;
        }

        Some(width.max(0.0))
    }
}

fn canonical_family_name(db: &Database, raw: &str) -> Option<String> {
    db.faces()
        .flat_map(|face| face.families.iter().map(|(family, _)| family))
        .find(|family| family.eq_ignore_ascii_case(raw))
        .cloned()
}

fn normalize_family_key(font_family: &str) -> String {
    let trimmed = font_family.trim();
    let family = if trimmed.is_empty() {
        "sans-serif"
    } else {
        trimmed
    };
    format!("{FONT_CACHE_VERSION}:{family}")
}

fn font_digest(data: &[u8]) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    data.hash(&mut hasher);
    hasher.finish()
}

fn cache_paths(family_key: &str) -> Option<(PathBuf, PathBuf)> {
    let base = std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".cache")))?;
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    family_key.hash(&mut hasher);
    let hash = hasher.finish();
    let dir = base.join("mmdr").join("font-cache");
    let font_path = dir.join(format!("{hash:x}.font"));
    let meta_path = dir.join(format!("{hash:x}.meta"));
    Some((font_path, meta_path))
}

fn load_cached_face(family_key: &str) -> Option<FontFace> {
    let (font_path, meta_path) = cache_paths(family_key)?;
    if !font_path.exists() || !meta_path.exists() {
        return None;
    }
    let bytes = fs::read(font_path).ok()?;
    let index: u32 = fs::read_to_string(meta_path).ok()?.trim().parse().ok()?;
    let face = Face::parse(&bytes, index).ok()?;
    let units_per_em = face.units_per_em().max(1);
    Some(FontFace::new(bytes, index, units_per_em))
}

#[cfg(test)]
mod tests {
    use super::*;
    use fontdb::{FaceInfo, ID, Language, Source};
    use std::sync::Arc;

    fn push_family(db: &mut Database, family: &str) -> ID {
        db.push_face_info(FaceInfo {
            id: ID::dummy(),
            source: Source::Binary(Arc::new(Vec::<u8>::new())),
            index: 0,
            families: vec![(family.to_string(), Language::English_UnitedStates)],
            post_script_name: family.replace(' ', ""),
            style: Style::Normal,
            weight: Weight::NORMAL,
            stretch: Stretch::Normal,
            monospaced: false,
        })
    }

    #[test]
    fn measure_empty_text_is_zero() {
        assert_eq!(measure_text_width("", 16.0, "sans-serif"), Some(0.0));
    }

    #[test]
    fn canonical_family_name_matches_case_insensitively() {
        let mut db = Database::new();
        push_family(&mut db, "Trebuchet MS");

        assert_eq!(
            canonical_family_name(&db, "trebuchet ms").as_deref(),
            Some("Trebuchet MS")
        );
    }

    #[test]
    fn normalize_family_key_uses_versioned_cache_namespace() {
        assert_eq!(
            normalize_family_key("trebuchet ms"),
            "v3-font-file-bytes:trebuchet ms"
        );
    }

    #[test]
    fn supplied_family_uses_direct_id_and_byte_specific_cache_key() {
        const NARROW: &[u8] = include_bytes!("../tests/fixtures/fonts/MmdrTest-Narrow.ttf");
        const WIDE: &[u8] = include_bytes!("../tests/fixtures/fonts/MmdrTest-Wide.ttf");

        let mut narrow = TextMeasurer::new();
        let system_id = push_family(&mut narrow.db, "MMDR Test");
        narrow.loaded_system_fonts = true;
        assert_eq!(narrow.load_font_data(NARROW.to_vec()), Ok(1));
        let resolved_id = narrow
            .supplied_face("mmdr test")
            .expect("supplied family should be recorded")
            .id;
        assert_ne!(resolved_id, system_id);
        assert!(
            narrow
                .db
                .face(resolved_id)
                .unwrap()
                .families
                .iter()
                .any(|(family, _)| family == "MMDR Test")
        );

        let narrow_key = narrow.cache_key("MMDR Test");
        let narrow_width = narrow.measure("AAAA", 1000.0, "MMDR Test").unwrap();
        let mut wide = TextMeasurer::new();
        wide.loaded_system_fonts = true;
        wide.load_font_data(WIDE.to_vec()).unwrap();
        let wide_key = wide.cache_key("MMDR Test");
        let wide_width = wide.measure("AAAA", 1000.0, "MMDR Test").unwrap();

        assert_ne!(narrow_key, wide_key);
        assert_eq!(narrow_width, 1600.0);
        assert_eq!(wide_width, 3600.0);
    }

    #[test]
    fn invalid_supplied_font_is_rejected() {
        let mut measurer = TextMeasurer::new();
        assert!(measurer.load_font_data(b"not a font".to_vec()).is_err());
    }
}
