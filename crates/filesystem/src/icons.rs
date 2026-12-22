//! Embedded 1,664-SVG file-icon registry, priority-preserving O(1)+`RegexSet` matcher,
//! and bounded LRU `resvg` RGBA rasterizer tinted to the active ZERTA theme.

use regex::RegexSetBuilder;
use resvg::tiny_skia::{Pixmap, Transform};
use resvg::usvg::{Options, Resolvers, Tree};
use serde::Deserialize;
use std::collections::{HashMap, VecDeque};
use std::sync::{Mutex, OnceLock};

const FILE_ICONS_JSON: &str = include_str!("../../../assets/icons/file-icons.json");
const FILE_ICONS_RULES_JSON: &str = include_str!("../../../assets/icons/file-icons-rules.json");

/// Maximum cached rasterized icon bitmaps in memory (`~1.5 MiB` worst case at 48×48 RGBA).
const MAX_RASTER_CACHE_ENTRIES: usize = 512;

/// Premultiplied RGBA8 rasterized icon bitmap ready for `egui::ColorImage::from_rgba_premultiplied`.
#[derive(Debug, Clone)]
pub struct RasterizedIcon {
    pub width: u32,
    pub height: u32,
    pub rgba_premultiplied: Vec<u8>,
}

#[derive(Debug, Deserialize)]
struct RawIconSvg {
    #[serde(default, deserialize_with = "deserialize_opt_dim")]
    width: Option<f32>,
    #[serde(default, deserialize_with = "deserialize_opt_dim")]
    height: Option<f32>,
    svg: String,
}

fn deserialize_opt_dim<'de, D>(deserializer: D) -> Result<Option<f32>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum DimValue {
        Float(f32),
        Int(i64),
        Str(String),
    }

    let opt = Option::<DimValue>::deserialize(deserializer)?;
    Ok(match opt {
        None => None,
        Some(DimValue::Float(v)) if v.is_finite() && v > 0.0 => Some(v),
        Some(DimValue::Int(v)) if v > 0 => Some(v as f32),
        Some(DimValue::Str(s)) => s
            .trim()
            .trim_end_matches("px")
            .parse::<f32>()
            .ok()
            .filter(|v| v.is_finite() && *v > 0.0),
        _ => None,
    })
}

#[derive(Debug, Deserialize)]
struct RawRulesFile {
    rules: Vec<[String; 2]>,
}

struct CompiledIconMatcher {
    icons: HashMap<String, RawIconSvg>,
    /// Simple lowercase extension -> `(original_rule_index, icon_key)`
    ext_map: HashMap<String, (usize, String)>,
    /// Complex regex rules compiled into a single multi-pattern DFA/NFA
    regex_set: Option<regex::RegexSet>,
    /// Parallel metadata for each entry in `regex_set`: `(original_rule_index, icon_key)`
    regex_meta: Vec<(usize, String)>,
}

impl std::fmt::Debug for CompiledIconMatcher {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CompiledIconMatcher")
            .field("icons", &self.icons.len())
            .field("ext_map", &self.ext_map.len())
            .field("regex_rules", &self.regex_meta.len())
            .finish()
    }
}

static MATCHER: OnceLock<CompiledIconMatcher> = OnceLock::new();

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct CacheKey {
    icon_key: String,
    fg_rgb: [u8; 3],
    bg_rgb: [u8; 3],
    size_px: u32,
}

#[derive(Debug, Default)]
struct RasterCache {
    map: HashMap<CacheKey, RasterizedIcon>,
    order: VecDeque<CacheKey>,
}

impl RasterCache {
    fn get(&self, key: &CacheKey) -> Option<RasterizedIcon> {
        self.map.get(key).cloned()
    }

    fn insert(&mut self, key: CacheKey, value: RasterizedIcon) {
        if self.map.contains_key(&key) {
            return;
        }
        while self.order.len() >= MAX_RASTER_CACHE_ENTRIES {
            if let Some(oldest) = self.order.pop_front() {
                self.map.remove(&oldest);
            } else {
                break;
            }
        }
        self.order.push_back(key.clone());
        self.map.insert(key, value);
    }
}

static RASTER_CACHE: OnceLock<Mutex<RasterCache>> = OnceLock::new();

fn matcher() -> &'static CompiledIconMatcher {
    MATCHER.get_or_init(build_matcher)
}

fn build_matcher() -> CompiledIconMatcher {
    let icons: HashMap<String, RawIconSvg> =
        serde_json::from_str(FILE_ICONS_JSON).unwrap_or_default();
    let rules_file: RawRulesFile =
        serde_json::from_str(FILE_ICONS_RULES_JSON).unwrap_or(RawRulesFile { rules: Vec::new() });

    let mut ext_map: HashMap<String, (usize, String)> = HashMap::new();
    let mut complex_patterns: Vec<String> = Vec::new();
    let mut regex_meta: Vec<(usize, String)> = Vec::new();

    for (idx, [pattern, icon_key]) in rules_file.rules.into_iter().enumerate() {
        if !icons.contains_key(&icon_key) {
            continue;
        }
        if let Some(simple_ext) = extract_simple_ci_extension(&pattern) {
            ext_map.entry(simple_ext).or_insert((idx, icon_key));
        } else if regex::Regex::new(&pattern).is_ok() {
            complex_patterns.push(pattern);
            regex_meta.push((idx, icon_key));
        }
    }

    let regex_set = if complex_patterns.is_empty() {
        None
    } else {
        RegexSetBuilder::new(&complex_patterns)
            .size_limit(32 * 1024 * 1024)
            .build()
            .ok()
    };

    CompiledIconMatcher {
        icons,
        ext_map,
        regex_set,
        regex_meta,
    }
}

/// Extracts `ext` from simple rules shaped exactly like `(?i)\.ext$`.
fn extract_simple_ci_extension(pattern: &str) -> Option<String> {
    let body = pattern.strip_prefix(r"(?i)\.")?.strip_suffix('$')?;
    if body.is_empty()
        || !body
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'+'))
    {
        return None;
    }
    Some(body.to_ascii_lowercase())
}

/// Returns total embedded SVG icons loaded from `assets/icons/file-icons.json`.
#[must_use]
pub fn icon_catalog_count() -> usize {
    matcher().icons.len()
}

/// Resolves the best matching icon key for `filename` preserving exact rule priority.
#[must_use]
pub fn match_filename_icon(filename: &str) -> Option<&'static str> {
    let m = matcher();

    let mut best: Option<(usize, &str)> = None;

    if let Some((_, ext)) = filename.rsplit_once('.') {
        if !ext.is_empty() && ext.len() <= 24 {
            let lower = ext.to_ascii_lowercase();
            if let Some((idx, icon)) = m.ext_map.get(&lower) {
                best = Some((*idx, icon.as_str()));
            }
        }
    }

    if let Some(ref set) = m.regex_set {
        for match_idx in set.matches(filename) {
            if let Some((orig_idx, icon)) = m.regex_meta.get(match_idx) {
                if best.is_none_or(|(cur_idx, _)| *orig_idx < cur_idx) {
                    best = Some((*orig_idx, icon.as_str()));
                }
            }
        }
    }

    best.map(|(_, icon)| icon)
}

/// Rasterizes an icon (`file-icons.json` key or built-in ZERTA special icon key) to a
/// square premultiplied RGBA8 bitmap tinted with `fg_rgb` (and `bg_rgb` cut-out accents).
#[must_use]
pub fn rasterize_icon(
    icon_key: &str,
    fg_rgb: [u8; 3],
    bg_rgb: [u8; 3],
    size_px: u32,
) -> Option<RasterizedIcon> {
    let clamped_px = size_px.clamp(12, 128);
    let cache_key = CacheKey {
        icon_key: icon_key.to_owned(),
        fg_rgb,
        bg_rgb,
        size_px: clamped_px,
    };

    let cache = RASTER_CACHE.get_or_init(|| Mutex::new(RasterCache::default()));
    if let Ok(guard) = cache.lock() {
        if let Some(hit) = guard.get(&cache_key) {
            return Some(hit);
        }
    }

    let (w, h, inner_svg) = resolve_svg_markup(icon_key, bg_rgb)?;
    let full_svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" width="{w}" height="{h}" fill="rgb({0},{1},{2})" color="rgb({0},{1},{2})">{inner_svg}</svg>"#,
        fg_rgb[0], fg_rgb[1], fg_rgb[2]
    );

    let raster = render_svg_scaled(&full_svg, clamped_px, clamped_px, true)?;
    if let Ok(mut guard) = cache.lock() {
        guard.insert(cache_key, raster.clone());
    }
    Some(raster)
}

/// Renders an arbitrary SVG XML string into a premultiplied RGBA8 bitmap fitting within
/// `(max_w, max_h)` without upscaling SVGs already smaller than the target bounds.
#[must_use]
pub fn render_svg_to_rgba(svg_xml: &str, max_w: u32, max_h: u32) -> Option<RasterizedIcon> {
    render_svg_scaled(svg_xml, max_w, max_h, false)
}

fn render_svg_scaled(
    svg_xml: &str,
    max_w: u32,
    max_h: u32,
    allow_upscale: bool,
) -> Option<RasterizedIcon> {
    let tree = Tree::from_str(svg_xml, &Options::default(), &Resolvers::default()).ok()?;
    let src_size = tree.size();
    let src_w = src_size.width().max(1.0);
    let src_h = src_size.height().max(1.0);

    let fit_scale = (max_w as f32 / src_w).min(max_h as f32 / src_h);
    let scale = if allow_upscale {
        fit_scale
    } else {
        fit_scale.min(1.0)
    };
    let target_w = ((src_w * scale).round() as u32).clamp(1, max_w.max(1));
    let target_h = ((src_h * scale).round() as u32).clamp(1, max_h.max(1));

    let mut pixmap = Pixmap::new(target_w, target_h)?;
    let sx = target_w as f32 / src_w;
    let sy = target_h as f32 / src_h;
    resvg::render(&tree, Transform::from_scale(sx, sy), &mut pixmap.as_mut());

    Some(RasterizedIcon {
        width: target_w,
        height: target_h,
        rgba_premultiplied: pixmap.take(),
    })
}

fn resolve_svg_markup(icon_key: &str, bg_rgb: [u8; 3]) -> Option<(f32, f32, String)> {
    let bg_css = format!("rgb({},{},{})", bg_rgb[0], bg_rgb[1], bg_rgb[2]);
    match icon_key {
        "zerta-theme" => Some((
            24.0,
            24.0,
            r#"<path d="M 17.9994,3.99805L 17.9994,2.99805C 17.9994,2.44604 17.5514,1.99805 16.9994,1.99805L 4.9994,1.99805C 4.4474,1.99805 3.9994,2.44604 3.9994,2.99805L 3.9994,6.99805C 3.9994,7.55005 4.4474,7.99805 4.9994,7.99805L 16.9994,7.99805C 17.5514,7.99805 17.9994,7.55005 17.9994,6.99805L 17.9994,5.99805L 18.9994,5.99805L 18.9994,9.99805L 8.9994,9.99805L 8.9994,20.998C 8.9994,21.55 9.4474,21.998 9.9994,21.998L 11.9994,21.998C 12.5514,21.998 12.9994,21.55 12.9994,20.998L 12.9994,11.998L 20.9994,11.998L 20.9994,3.99805L 17.9994,3.99805 Z"/>"#.to_owned(),
        )),
        "zerta-themes-dir" => Some((
            24.0,
            24.0,
            format!(
                r#"<path d="m9.9994 3.9981h-6c-1.105 0-1.99 0.896-1.99 2l-0.01 12c0 1.104 0.895 2 2 2h16c1.104 0 2-0.896 2-2v-9.9999c0-1.104-0.896-2-2-2h-8l-1.9996-2z"/><path d="m18.8 9.3628v-0.43111c0-0.23797-0.19314-0.43111-0.43111-0.43111h-5.173c-0.23797 0-0.43111 0.19313-0.43111 0.43111v1.7244c0 0.23797 0.19314 0.43111 0.43111 0.43111h5.1733c0.23797 0 0.43111-0.19314 0.43111-0.43111v-0.43111h0.43111v1.7244h-4.3111v4.7422c0 0.23797 0.19314 0.43111 0.43111 0.43111h0.86221c0.23797 0 0.43111-0.19314 0.43111-0.43111v-3.879h3.449v-3.4492z" fill="{bg_css}"/>"#
            ),
        )),
        "zerta-kblayout" => Some((
            24.0,
            24.0,
            r#"<path d="M 18.9994,9.99807L 16.9994,9.99807L 16.9994,7.99807L 18.9994,7.99807M 18.9994,12.9981L 16.9994,12.9981L 16.9994,10.9981L 18.9994,10.9981M 15.9994,9.99807L 13.9994,9.99807L 13.9994,7.99807L 15.9994,7.99807M 15.9994,12.9981L 13.9994,12.9981L 13.9994,10.9981L 15.9994,10.9981M 15.9994,16.9981L 7.99941,16.9981L 7.99941,14.9981L 15.9994,14.9981M 6.99941,9.99807L 4.99941,9.99807L 4.99941,7.99807L 6.99941,7.99807M 6.99941,12.9981L 4.99941,12.9981L 4.99941,10.9981L 6.99941,10.9981M 7.99941,10.9981L 9.99941,10.9981L 9.99941,12.9981L 7.99941,12.9981M 7.99941,7.99807L 9.99941,7.99807L 9.99941,9.99807L 7.99941,9.99807M 10.9994,10.9981L 12.9994,10.9981L 12.9994,12.9981L 10.9994,12.9981M 10.9994,7.99807L 12.9994,7.99807L 12.9994,9.99807L 10.9994,9.99807M 19.9994,4.99807L 3.99941,4.99807C 2.89441,4.99807 2.0094,5.89406 2.0094,6.99807L 1.99941,16.9981C 1.99941,18.1021 2.89441,18.9981 3.99941,18.9981L 19.9994,18.9981C 21.1034,18.9981 21.9994,18.1021 21.9994,16.9981L 21.9994,6.99807C 21.9994,5.89406 21.1034,4.99807 19.9994,4.99807 Z"/>"#.to_owned(),
        )),
        "zerta-kblayouts-dir" => Some((
            24.0,
            24.0,
            format!(
                r#"<path d="m9.9994 3.9981h-6c-1.105 0-1.99 0.896-1.99 2l-0.01 12c0 1.104 0.895 2 2 2h16c1.104 0 2-0.896 2-2v-9.9999c0-1.104-0.896-2-2-2h-8l-1.9996-2z"/><path d="m17.48 11.949h-1.14v-1.14h1.14m0 2.8499h-1.14v-1.14h1.14m-1.7099-0.56999h-1.14v-1.14h1.14m0 2.8499h-1.14v-1.14h1.14m0 3.4199h-4.56v-1.14h4.56m-5.13-2.85h-1.1399v-1.14h1.14m0 2.8499h-1.1399v-1.14h1.14m0.56998 0h1.14v1.14h-1.14m0-2.8499h1.14v1.14h-1.14m1.7099 0.56999h1.14v1.14h-1.14m0-2.8499h1.14v1.14h-1.14m5.13-2.8494h-9.1199c-0.62982 0-1.1343 0.51069-1.1343 1.14l-0.0057 5.6998c0 0.62925 0.51013 1.14 1.14 1.14h9.1196c0.62925 0 1.14-0.5107 1.14-1.14v-5.6998c0-0.62926-0.5107-1.14-1.14-1.14z" fill="{bg_css}"/>"#
            ),
        )),
        "zerta-settings" | "zerta-shortcuts" => Some((
            24.0,
            24.0,
            r#"<path d="M 11.9994,15.498C 10.0664,15.498 8.49939,13.931 8.49939,11.998C 8.49939,10.0651 10.0664,8.49805 11.9994,8.49805C 13.9324,8.49805 15.4994,10.0651 15.4994,11.998C 15.4994,13.931 13.9324,15.498 11.9994,15.498 Z M 19.4284,12.9741C 19.4704,12.6531 19.4984,12.329 19.4984,11.998C 19.4984,11.6671 19.4704,11.343 19.4284,11.022L 21.5414,9.36804C 21.7294,9.21606 21.7844,8.94604 21.6594,8.73004L 19.6594,5.26605C 19.5354,5.05005 19.2734,4.96204 19.0474,5.04907L 16.5584,6.05206C 16.0424,5.65607 15.4774,5.32104 14.8684,5.06903L 14.4934,2.41907C 14.4554,2.18103 14.2484,1.99805 13.9994,1.99805L 9.99939,1.99805C 9.74939,1.99805 9.5434,2.18103 9.5054,2.41907L 9.1304,5.06805C 8.52039,5.32104 7.95538,5.65607 7.43939,6.05206L 4.95139,5.04907C 4.7254,4.96204 4.46338,5.05005 4.33939,5.26605L 2.33939,8.73004C 2.21439,8.94604 2.26938,9.21606 2.4574,9.36804L 4.5694,11.022C 4.5274,11.342 4.49939,11.6671 4.49939,11.998C 4.49939,12.329 4.5274,12.6541 4.5694,12.9741L 2.4574,14.6271C 2.26938,14.78 2.21439,15.05 2.33939,15.2661L 4.33939,18.73C 4.46338,18.946 4.7254,19.0341 4.95139,18.947L 7.4404,17.944C 7.95639,18.34 8.52139,18.675 9.1304,18.9271L 9.5054,21.577C 9.5434,21.8151 9.74939,21.998 9.99939,21.998L 13.9994,21.998C 14.2484,21.998 14.4554,21.8151 14.4934,21.577L 14.8684,18.9271C 15.4764,18.6741 16.0414,18.34 16.5574,17.9431L 19.0474,18.947C 19.2734,19.0341 19.5354,18.946 19.6594,18.73L 21.6594,15.2661C 21.7844,15.05 21.7294,14.78 21.5414,14.6271L 19.4284,12.9741 Z"/>"#.to_owned(),
        )),
        other => {
            let m = matcher();
            let raw = m
                .icons
                .get(other)
                .or_else(|| m.icons.get("file"))
                .or_else(|| m.icons.get("other"))?;
            Some((
                raw.width.unwrap_or(512.0).max(1.0),
                raw.height.unwrap_or(512.0).max(1.0),
                raw.svg.clone(),
            ))
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn loads_all_1664_svg_icons_matches_common_files_and_rasterizes_cleanly() {
        assert_eq!(icon_catalog_count(), 1_664);
        assert_eq!(match_filename_icon("main.rs"), Some("rust"));
        assert_eq!(match_filename_icon("Cargo.toml"), Some("toml"));
        assert_eq!(match_filename_icon("photo.png"), Some("image"));
        assert_eq!(match_filename_icon("song.mp3"), Some("audio"));
        assert_eq!(match_filename_icon("clip.mp4"), Some("video"));

        let rust_img = rasterize_icon("rust", [170, 207, 209], [5, 8, 13], 32).unwrap();
        assert_eq!(rust_img.width, 32);
        assert_eq!(rust_img.height, 32);
        assert_eq!(rust_img.rgba_premultiplied.len(), 32 * 32 * 4);
        assert!(rust_img.rgba_premultiplied.iter().any(|&b| b > 0));

        let theme_img =
            rasterize_icon("zerta-themes-dir", [170, 207, 209], [5, 8, 13], 32).unwrap();
        assert_eq!(theme_img.width, 32);
        assert!(theme_img.rgba_premultiplied.iter().any(|&b| b > 0));

        // Verify string-dimension (`"64"`, `currentColor`) and null-dimension icons load cleanly
        let gh_img = rasterize_icon("github", [170, 207, 209], [5, 8, 13], 32).unwrap();
        assert_eq!(gh_img.width, 32);
        assert!(gh_img.rgba_premultiplied.iter().any(|&b| b > 0));

        let dyalog_img = rasterize_icon("dyalog", [170, 207, 209], [5, 8, 13], 32).unwrap();
        assert_eq!(dyalog_img.width, 32);
        assert!(dyalog_img.rgba_premultiplied.iter().any(|&b| b > 0));
    }
}
