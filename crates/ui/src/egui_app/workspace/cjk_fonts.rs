//! #853 Part 2: the CJK interface face on the SolidCraft UI kit (decision
//! 659-solidcraft-look).
//!
//! The kit's weight families (IBM Plex Sans, OFL 1.1) stay in place; the
//! bundled Noto Sans CJK SC subset is added on top as a fallback for the
//! characters IBM Plex lacks, so a translated label renders in Chinese while
//! the kit's medium/semibold/bold text keeps its own faces.
//!
//! The face is bound as the last fallback of the kit's weight families on
//! the frame edge ([`sync`]), and follows `camcraft_i18n::lang()` there:
//! a `CAMCRAFT_LANG` override cannot be undone by a font swap, and a
//! re-theme (`theme::apply` installs the kit's base definitions again)
//! re-applies the CJK face on the next frame. The fallback is always
//! installed so a language picker showing `简体中文` cannot panic on a
//! missing glyph even before a language is picked.
//!
//! Provenance: our own glue over `solidcraft_look::fonts::definitions()` and
//! `egui::FontDefinitions` (MIT OR Apache-2.0 / OFL-1.1); the bundled TTF is
//! a subset of Noto Sans CJK SC (OFL 1.1, `assets/ui/fonts/OFL.txt`).

use camcraft_i18n::{Lang, lang};
use egui::{FontDefinitions, FontFamily};

/// The bundled CJK subset, covering every non-ASCII character in
/// `assets/i18n/zh-CN.toml` (structural test below).
pub(crate) const CJK_FONT_BYTES: &[u8] =
    include_bytes!("../../../../../assets/ui/fonts/NotoSansSC-Regular-Subset.ttf");

/// The family name we give the bundled face in egui's definitions. Not one of
/// the kit's weight families, so it never displaces a Plex face.
pub(crate) const CJK_FAMILY: &str = "camcraft-cjk";

/// The kit's base definitions with the CJK fallback appended. The fallback
/// is always installed: the language picker draws `简体中文` in every
/// language, and egui panics on a missing glyph, so no Context may be left
/// without the face. `language` is taken so the seam stays driven by
/// `camcraft_i18n::lang()` on the frame edge.
#[must_use]
pub(crate) fn install_for(_language: Lang) -> FontDefinitions {
    let mut fonts = solidcraft_look::fonts::definitions();
    fonts.font_data.insert(CJK_FAMILY.into(), std::sync::Arc::new(egui::FontData::from_static(CJK_FONT_BYTES)));
    // The kit's own families stay first (Plex covers Latin, so its weight
    // families keep their glyphs); CJK is the last fallback in each family.
    for family in solidcraft_ui_kit::type_face::sans_families() {
        if let Some(faces) = fonts.families.get_mut(&family)
            && !faces.iter().any(|name| name == CJK_FAMILY)
        {
            faces.push(CJK_FAMILY.into());
        }
    }
    if let Some(faces) = fonts.families.get_mut(&FontFamily::Proportional)
        && !faces.iter().any(|name| name == CJK_FAMILY)
    {
        faces.push(CJK_FAMILY.into());
    }
    fonts
}

/// Frame-edge sync: set the font definitions when the kit's base was
/// installed without our CJK fallback (startup, or a re-theme via
/// `theme::apply`). Reads `camcraft_i18n::lang()` directly, so
/// `CAMCRAFT_LANG` always wins and a font swap never undoes it.
pub(crate) fn sync(ctx: &egui::Context) {
    let expected = install_for(lang());
    let current = ctx.fonts(|f| f.definitions().clone());
    if solidcraft_ui_kit::type_face::sans_families().iter().all(|family| {
        expected.families.get(family) == current.families.get(family)
    }) && current.font_data.contains_key(CJK_FAMILY) {
        return;
    }
    // `set_fonts` rebuilds the font atlas; only the change edge pays for it.
    ctx.set_fonts(expected);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::egui_app::workspace;

    /// Parse a TTF `cmap` (format 4 and 12) to check that every non-ASCII
    /// character in the shipped catalogue has a glyph. No font library in
    /// the build: a small, honest reader for the subset we ship.
    fn cmap_codepoints(ttf: &[u8]) -> Vec<u32> {
        let u16_at = |off: usize| -> u16 {
            u16::from_be_bytes([ttf[off], ttf[off + 1]])
        };
        let u32_at = |off: usize| -> u32 {
            u32::from_be_bytes([ttf[off], ttf[off + 1], ttf[off + 2], ttf[off + 3]])
        };
        assert_eq!(&ttf[..4], &[0x00, 0x01, 0x00, 0x00], "the bundled face must be TrueType (glyf), not CFF/OTTO");
        let num_tables = u16_at(4) as usize;
        let mut cmap_off = None;
        for i in 0..num_tables {
            let rec = 12 + i * 16;
            if &ttf[rec..rec + 4] == b"cmap" {
                cmap_off = Some(u32_at(rec + 8) as usize);
                break;
            }
        }
        let cmap = cmap_off.expect("cmap table");
        let num_sub = u16_at(cmap + 2) as usize;
        let mut out = Vec::new();
        for i in 0..num_sub {
            let rec = cmap + 4 + i * 8;
            let platform = u16_at(rec);
            let encoding = u16_at(rec + 2);
            let sub_off = cmap + u32_at(rec + 4) as usize;
            let format = u16_at(sub_off);
            if !((platform == 3 && (encoding == 1 || encoding == 10)) || platform == 0) {
                continue;
            }
            match format {
                4 => {
                    let seg_count = u16_at(sub_off + 6) as usize / 2;
                    let end = sub_off + 14;
                    let start = end + seg_count * 2 + 2;
                    let delta = start + seg_count * 2;
                    let range_off = delta + seg_count * 2;
                    for s in 0..seg_count {
                        let end_code = u16_at(end + s * 2);
                        let start_code = u16_at(start + s * 2);
                        let id_delta = u16_at(delta + s * 2);
                        let id_range = u16_at(range_off + s * 2);
                        if start_code == 0xFFFF {
                            continue;
                        }
                        for cp in start_code..=end_code {
                            let gid = if id_range == 0 {
                                cp.wrapping_add(id_delta)
                            } else {
                                let ro = range_off + s * 2 + id_range as usize
                                    + (cp - start_code) as usize * 2;
                                let g = u16_at(ro);
                                if g == 0 { 0 } else { g.wrapping_add(id_delta) }
                            };
                            if gid != 0 {
                                out.push(u32::from(cp));
                            }
                        }
                    }
                }
                12 => {
                    let groups = u32_at(sub_off + 12) as usize;
                    for g in 0..groups {
                        let rec = sub_off + 16 + g * 12;
                        let start = u32_at(rec);
                        let end = u32_at(rec + 4);
                        if u32_at(rec + 8) != 0 {
                            out.extend(start..=end);
                        }
                    }
                }
                _ => {}
            }
        }
        out
    }

    #[test]
    fn bundled_face_covers_every_non_ascii_catalogue_character() {
        let cmap = cmap_codepoints(CJK_FONT_BYTES);
        assert!(!cmap.is_empty(), "cmap has glyphs");
        let catalogue = include_str!("../../../../../assets/i18n/zh-CN.toml");
        let missing: Vec<char> = catalogue
            .chars()
            .filter(|c| !c.is_ascii() && !cmap.contains(&(*c as u32)))
            .collect();
        assert!(missing.is_empty(), "the bundled face is missing: {}", missing.iter().collect::<String>());
    }

    #[test]
    fn the_font_base_keeps_the_kit_weight_families() {
        let base = solidcraft_look::fonts::definitions();
        assert!(workspace::weights_bound(&base), "the kit's weight families are bound in the base");
    }

    #[test]
    fn the_translated_face_is_added_on_top_of_the_base() {
        let base = solidcraft_look::fonts::definitions();
        for language in Lang::ALL {
            let defs = install_for(language);
            assert_eq!(defs.font_data.len(), base.font_data.len() + 1);
            assert!(defs.font_data.contains_key(CJK_FAMILY));
            for family in solidcraft_ui_kit::type_face::sans_families() {
                let before = base.families.get(&family).cloned().unwrap_or_default();
                let after = defs.families.get(&family).cloned().unwrap_or_default();
                assert!(after.starts_with(&before), "{family:?}: the kit's faces stay first");
                assert_eq!(after.last().map(String::as_str), Some(CJK_FAMILY), "{family:?}: CJK is the fallback");
            }
        }
    }

    #[test]
    fn the_face_follows_the_language_and_survives_a_theme_swap() {
        let ctx = egui::Context::default();
        // egui's Fonts is created on the first `Context::run`, so start one
        // empty frame before inspecting live definitions.
        ctx.run_ui(egui::RawInput::default(), |_| {}).textures_delta.clear();
        let prev = lang();
        camcraft_i18n::set_lang(Lang::En);
        sync(&ctx);
        assert!(ctx.fonts(|f| f.definitions().font_data.contains_key(CJK_FAMILY)), "En: the picker can still draw 简体中文");
        camcraft_i18n::set_lang(Lang::ZhCn);
        sync(&ctx);
        assert!(ctx.fonts(|f| f.definitions().font_data.contains_key(CJK_FAMILY)), "ZhCn: CJK face");
        // A theme swap re-installs the kit's base definitions; reapply puts the
        // CJK fallback back without changing the language.
        solidcraft_look::fonts::install(&ctx);
        assert!(!ctx.fonts(|f| f.definitions().font_data.contains_key(CJK_FAMILY)), "the theme swap reset the defs");
        sync(&ctx);
        assert!(ctx.fonts(|f| f.definitions().font_data.contains_key(CJK_FAMILY)), "sync restores the fallback");
        camcraft_i18n::set_lang(prev);
    }
}
