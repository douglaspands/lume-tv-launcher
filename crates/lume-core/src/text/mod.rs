//! Text and icon rendering: layout, measurement and an on-demand glyph atlas.
//!
//! Glyphs are rasterized on the CPU with `fontdue` at the final device size and only
//! when they are first drawn, so the atlas holds just what is on screen.
//! There is no shaping or right-to-left support yet: glyphs are laid out in logical
//! order with the font's kerning pairs.
//!
//! Per frame:
//! 1. [`TextEngine::begin_frame`]
//! 2. build the UI with [`TextEngine::draw`] and friends
//! 3. [`TextEngine::end_frame`]; if it returns `true` the atlas was rebuilt mid-frame,
//!    so the quads emitted so far point at stale texture coordinates and the UI must
//!    be built again (this settles after one extra pass)
//! 4. upload [`TextEngine::take_updates`] to the GPU

mod atlas;
mod fallback;
mod shadow;
mod system_fonts;

pub use atlas::{Atlas, Slot, Update, MAX_HEIGHT, MAX_WIDTH};
pub use fallback::{FallbackFonts, NoFallback};
pub use system_fonts::{parse_fonts_xml, FontCandidate, SystemFonts};

use crate::fonts;
use crate::render::{DisplayList, Rect};
use crate::theme::Color;
use fontdue::{Font, FontSettings};
use std::borrow::Cow;
use std::collections::{HashMap, HashSet};

const ELLIPSIS: char = '\u{2026}';

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextStyle {
    /// Font size in logical px.
    pub size: f32,
    /// CSS weight; the nearest embedded face is used.
    pub weight: u16,
    /// Extra space after every glyph, in logical px.
    pub letter_spacing: f32,
}

impl TextStyle {
    pub const fn new(size: f32, weight: u16) -> TextStyle {
        TextStyle {
            size,
            weight,
            letter_spacing: 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Start,
    Center,
    End,
}

/// Vertical metrics of a style, in logical px.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextMetrics {
    pub ascent: f32,
    pub descent: f32,
    /// Height of capital letters; text is centered vertically on it.
    pub cap_height: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum FontId {
    /// Index into the embedded text faces.
    Text(u8),
    /// Index into the Cyrillic companions of the text faces (same index, same weight).
    Script(u8),
    Icons,
    /// Index into the fallback provider.
    Fallback(u16),
}

/// What a glyph's bitmap in the atlas holds: the glyph itself or one of the two layers of the text
/// shadow, a real blur of the glyph (see `shadow.rs`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum GlyphVariant {
    #[default]
    Plain,
    /// The text shadow (`--text-shadow`), close to the letters, stored smaller (see `factor_for`).
    Shadow,
}

impl GlyphVariant {
    /// The shadow token the variant blurs with (`None` for the glyph itself).
    pub fn shadow(self) -> Option<crate::theme::Shadow> {
        match self {
            GlyphVariant::Plain => None,
            GlyphVariant::Shadow => Some(crate::theme::vars::TEXT_SHADOW),
        }
    }

    /// Device px per atlas texel for a shadow layer blurred by `sigma` device px: a blur has no
    /// detail finer than itself, so the layer is kept as small as leaves at least about one texel
    /// of sigma, and stretched back with linear filtering. At most 8x: stretched 16x, the halo
    /// showed lumps and a visible edge over a white wallpaper on the TV.
    fn factor_for(sigma: f32) -> u32 {
        let mut factor = 1;
        while factor < 8 && sigma / (factor * 2) as f32 >= 1.1 {
            factor *= 2;
        }
        factor
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct GlyphKey {
    font: FontId,
    glyph: u16,
    /// Device size in quarter pixels.
    size4: u32,
    variant: GlyphVariant,
}

/// A text's shadow layer: the whole line blurred at once, as CSS does, so the shadows of letters
/// close together do not add up into darker blotches.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct RunKey {
    text: String,
    /// `TextStyle::size` and `letter_spacing` as bits (logical px; the scale is the engine's).
    size: u32,
    weight: u16,
    spacing: u32,
    variant: GlyphVariant,
}

/// A bitmap ready for the atlas, and where it sits (see [`GlyphEntry`]).
struct Raster {
    width: u32,
    height: u32,
    bitmap: Vec<u8>,
    left: i32,
    bottom: i32,
    factor: u32,
}

#[derive(Clone, Copy, Debug)]
struct GlyphEntry {
    /// `None` for glyphs without pixels, such as the space.
    slot: Option<Slot>,
    /// Offset of the bitmap's left edge from the pen, in device px.
    left: i32,
    /// Offset of the bitmap's bottom edge above the baseline, in device px.
    bottom: i32,
    /// Device px per atlas texel (the halo is stored smaller and stretched with linear filtering).
    factor: u32,
}

/// A glyph found for a character, before rasterization.
#[derive(Clone, Copy)]
struct Resolved {
    font: FontId,
    glyph: u16,
}

pub struct TextEngine {
    faces: Vec<(u16, Font)>,
    /// Cyrillic companion of each face in `faces`, at the same index.
    scripts: Vec<Font>,
    icons: Font,
    fallback: Box<dyn FallbackFonts>,
    atlas: Atlas,
    cache: HashMap<GlyphKey, GlyphEntry>,
    used: HashSet<GlyphKey>,
    /// The shadow layers of whole texts, and those drawn in this frame.
    runs: HashMap<RunKey, GlyphEntry>,
    runs_used: HashSet<RunKey>,
    scale: f32,
    /// Set when the atlas was rebuilt during the current frame.
    invalidated: bool,
}

impl TextEngine {
    pub fn new(scale: f32) -> TextEngine {
        TextEngine::with_fallback(scale, Box::new(NoFallback))
    }

    pub fn with_fallback(scale: f32, fallback: Box<dyn FallbackFonts>) -> TextEngine {
        let load = |data: &[u8]| {
            Font::from_bytes(data, FontSettings::default()).expect("embedded font is valid")
        };
        TextEngine {
            faces: fonts::TEXT_FACES
                .iter()
                .map(|(weight, data)| (*weight, load(data)))
                .collect(),
            scripts: fonts::CYRILLIC_FACES
                .iter()
                .map(|(_, data)| load(data))
                .collect(),
            icons: load(fonts::ICONS),
            fallback,
            atlas: Atlas::new(),
            cache: HashMap::new(),
            used: HashSet::new(),
            runs: HashMap::new(),
            runs_used: HashSet::new(),
            scale,
            invalidated: false,
        }
    }

    pub fn scale(&self) -> f32 {
        self.scale
    }

    /// Changes the device scale. Every rasterized glyph is discarded.
    pub fn set_scale(&mut self, scale: f32) {
        if (scale - self.scale).abs() > f32::EPSILON {
            self.scale = scale;
            self.clear();
        }
    }

    /// Drops all rasterized glyphs (language or scale change) and starts a new atlas.
    pub fn clear(&mut self) {
        self.cache.clear();
        self.used.clear();
        self.runs.clear();
        self.runs_used.clear();
        self.atlas = Atlas::new();
        self.invalidated = true;
    }

    /// Releases memory held for sleeping: glyphs, the atlas bitmap and fallback fonts.
    pub fn release(&mut self) {
        self.clear();
        self.fallback.release();
    }

    pub fn atlas(&self) -> &Atlas {
        &self.atlas
    }

    /// Number of glyphs currently in the cache.
    #[doc(hidden)]
    pub fn run_count(&self) -> usize {
        self.runs.len()
    }

    pub fn cached_glyphs(&self) -> usize {
        self.cache.len()
    }

    pub fn begin_frame(&mut self) {
        self.used.clear();
        self.runs_used.clear();
        self.invalidated = false;
    }

    /// Returns `true` when the frame must be built again (see the module docs).
    pub fn end_frame(&mut self) -> bool {
        std::mem::take(&mut self.invalidated)
    }

    /// Pending GPU updates for the atlas.
    pub fn take_updates(&mut self) -> Vec<Update> {
        self.atlas.take_updates()
    }

    pub fn metrics(&self, style: &TextStyle) -> TextMetrics {
        let px = style.size * self.scale;
        let font = &self.faces[self.face_index(style.weight)].1;
        let line = font
            .horizontal_line_metrics(px)
            .expect("the font has horizontal metrics");
        let cap = font.metrics('H', px).height as f32;
        TextMetrics {
            ascent: line.ascent / self.scale,
            descent: -line.descent / self.scale,
            cap_height: cap / self.scale,
        }
    }

    /// Width of `text` in logical px, without drawing it.
    pub fn measure(&mut self, text: &str, style: &TextStyle) -> f32 {
        let (width, _) = self.pen_positions(text, style, |_, _, _| {});
        width / self.scale
    }

    /// Where the ink of `text` starts and ends, in logical px from the pen start (`None` when it
    /// has no ink). The advance of [`measure`](Self::measure) includes the side bearings; this does
    /// not, for text aligned by its ink.
    pub fn ink_span(&mut self, text: &str, style: &TextStyle) -> Option<(f32, f32)> {
        let px = style.size * self.scale;
        let mut glyphs = Vec::new();
        self.pen_positions(text, style, |key, pen, _| glyphs.push((key, pen)));
        let mut span: Option<(f32, f32)> = None;
        for (key, pen) in glyphs {
            let metrics = self.font(key.font).metrics_indexed(key.glyph, px);
            if metrics.width == 0 {
                continue;
            }
            let left = pen + metrics.xmin as f32;
            let right = left + metrics.width as f32;
            span = Some(span.map_or((left, right), |(l, r)| (l.min(left), r.max(right))));
        }
        span.map(|(l, r)| (l / self.scale, r / self.scale))
    }

    /// Shortens `text` with an ellipsis until it fits in `max_width` logical px.
    pub fn ellipsize<'a>(
        &mut self,
        text: &'a str,
        style: &TextStyle,
        max_width: f32,
    ) -> Cow<'a, str> {
        if text.is_empty() || max_width <= 0.0 {
            return Cow::Borrowed("");
        }

        let px = style.size * self.scale;
        let spacing = style.letter_spacing * self.scale;
        let ellipsis_res = self.resolve(ELLIPSIS, style.weight);
        let ellipsis_font = self.font(ellipsis_res.font);
        let ellipsis_advance = ellipsis_font
            .metrics_indexed(ellipsis_res.glyph, px)
            .advance_width;
        let ellipsis_w = (ellipsis_advance + spacing) / self.scale;

        let mut pen = 0.0f32;
        let mut previous: Option<Resolved> = None;
        let mut best_end = 0usize;

        let mut pen_at_trimmed = 0.0f32;
        let mut last_non_ws_res: Option<Resolved> = None;
        let mut last_non_ws_end = 0usize;

        for (idx, ch) in text.char_indices() {
            let resolved = self.resolve(ch, style.weight);
            let font = self.font(resolved.font);
            if let Some(prev) = previous.filter(|p| p.font == resolved.font) {
                if let Some(kern) = font.horizontal_kern_indexed(prev.glyph, resolved.glyph, px) {
                    pen += kern;
                }
            }
            let advance = font.metrics_indexed(resolved.glyph, px).advance_width;
            pen += advance + spacing;
            previous = Some(resolved);

            let char_end = idx + ch.len_utf8();
            if !ch.is_whitespace() {
                last_non_ws_end = char_end;
                pen_at_trimmed = pen;
                last_non_ws_res = Some(resolved);
            }

            if last_non_ws_end > 0 {
                let mut cand_pen = pen_at_trimmed;
                if let Some(prev) = last_non_ws_res.filter(|p| p.font == ellipsis_res.font) {
                    let e_font = self.font(ellipsis_res.font);
                    if let Some(kern) =
                        e_font.horizontal_kern_indexed(prev.glyph, ellipsis_res.glyph, px)
                    {
                        cand_pen += kern;
                    }
                }
                cand_pen += ellipsis_advance + spacing;
                let cand_w = cand_pen / self.scale;
                if cand_w <= max_width {
                    best_end = last_non_ws_end;
                }
            }
        }

        let width = pen / self.scale;
        if width <= max_width {
            Cow::Borrowed(text)
        } else if ellipsis_w > max_width {
            Cow::Borrowed("")
        } else if best_end == 0 {
            Cow::Borrowed("…")
        } else {
            Cow::Owned(format!("{}…", &text[..best_end]))
        }
    }

    fn pen_positions_and_width(
        &mut self,
        text: &str,
        style: &TextStyle,
    ) -> (Vec<(GlyphKey, f32)>, f32) {
        let mut quads = Vec::new();
        let (pen, _) = self.pen_positions(text, style, |key, pen, _| quads.push((key, pen)));
        let width = pen / self.scale;
        (quads, width)
    }

    fn emit_quads(
        &mut self,
        list: &mut DisplayList,
        quads: &[(GlyphKey, f32)],
        x: f32,
        baseline_y: f32,
        color: Color,
        variant: GlyphVariant,
    ) {
        let scale = self.scale;
        let origin = x * scale;
        let baseline = (baseline_y * scale).round();
        for &(key, pen) in quads {
            let Some(entry) = self.glyph(GlyphKey { variant, ..key }) else {
                continue;
            };
            let Some(slot) = entry.slot else { continue };
            let factor = entry.factor as f32;
            let left = (origin + pen).round() + entry.left as f32;
            let top = baseline - entry.bottom as f32 - slot.height as f32 * factor;
            let (aw, ah) = (self.atlas.width() as f32, self.atlas.height() as f32);
            list.glyph(
                Rect::new(
                    left / scale,
                    top / scale,
                    slot.width as f32 * factor / scale,
                    slot.height as f32 * factor / scale,
                ),
                Rect::new(
                    slot.x as f32 / aw,
                    slot.y as f32 / ah,
                    slot.width as f32 / aw,
                    slot.height as f32 / ah,
                ),
                color,
            );
        }
    }

    /// Draws `text` with its pen starting at `x` on the baseline `baseline_y` (logical px).
    pub fn draw(
        &mut self,
        list: &mut DisplayList,
        text: &str,
        x: f32,
        baseline_y: f32,
        style: &TextStyle,
        color: Color,
    ) {
        let (quads, _) = self.pen_positions_and_width(text, style);
        self.emit_quads(list, &quads, x, baseline_y, color, GlyphVariant::Plain);
    }

    /// Like [`draw`](Self::draw), over the text shadow: the halo, then the contact layer, each at
    /// its token's offset and in its token's color faded by `shadow` (0..1; pass the text's own
    /// opacity so they fade together), then the text in `color`.
    /// Three quads per letter, the layers of the whole text before the text itself.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_shadowed(
        &mut self,
        list: &mut DisplayList,
        text: &str,
        x: f32,
        baseline_y: f32,
        style: &TextStyle,
        color: Color,
        shadow: f32,
    ) {
        let (quads, _) = self.pen_positions_and_width(text, style);
        let opacity = shadow;
        for variant in [GlyphVariant::Shadow] {
            let Some(shadow) = variant.shadow() else {
                continue;
            };
            if shadow.color.a == 0 || opacity <= 0.0 || text.trim().is_empty() {
                continue;
            }
            let key = RunKey {
                text: text.to_owned(),
                size: style.size.to_bits(),
                weight: style.weight,
                spacing: style.letter_spacing.to_bits(),
                variant,
            };
            let Some(entry) = self.run(key) else { continue };
            let Some(slot) = entry.slot else { continue };
            let scale = self.scale;
            let factor = entry.factor as f32;
            let left = ((x + shadow.offset_x) * scale).round() + entry.left as f32;
            let baseline = ((baseline_y + shadow.offset_y) * scale).round();
            let top = baseline - entry.bottom as f32 - slot.height as f32 * factor;
            let (aw, ah) = (self.atlas.width() as f32, self.atlas.height() as f32);
            list.glyph(
                Rect::new(
                    left / scale,
                    top / scale,
                    slot.width as f32 * factor / scale,
                    slot.height as f32 * factor / scale,
                ),
                Rect::new(
                    slot.x as f32 / aw,
                    slot.y as f32 / ah,
                    slot.width as f32 / aw,
                    slot.height as f32 / ah,
                ),
                fade(shadow.color, opacity),
            );
        }
        self.emit_quads(list, &quads, x, baseline_y, color, GlyphVariant::Plain);
    }

    /// Like [`draw_line`](Self::draw_line), over the text shadow (see
    /// [`draw_shadowed`](Self::draw_shadowed)).
    #[allow(clippy::too_many_arguments)]
    pub fn draw_line_shadowed(
        &mut self,
        list: &mut DisplayList,
        text: &str,
        rect: Rect,
        align: Align,
        style: &TextStyle,
        color: Color,
        shadow: f32,
    ) {
        let text = self.ellipsize(text, style, rect.w);
        let width = self.measure(&text, style);
        let x = match align {
            Align::Start => rect.x,
            Align::Center => rect.x + (rect.w - width) / 2.0,
            Align::End => rect.right() - width,
        };
        let baseline = rect.center().1 + self.metrics(style).cap_height / 2.0;
        self.draw_shadowed(list, &text, x, baseline, style, color, shadow);
    }

    /// Draws one line inside `rect`, ellipsized to its width, aligned horizontally
    /// and centered vertically on the capital letters.
    pub fn draw_line(
        &mut self,
        list: &mut DisplayList,
        text: &str,
        rect: Rect,
        align: Align,
        style: &TextStyle,
        color: Color,
    ) {
        let text = self.ellipsize(text, style, rect.w);
        let (quads, width) = self.pen_positions_and_width(&text, style);
        let x = match align {
            Align::Start => rect.x,
            Align::Center => rect.x + (rect.w - width) / 2.0,
            Align::End => rect.right() - width,
        };
        let metrics = self.metrics(style);
        let baseline = rect.center().1 + metrics.cap_height / 2.0;
        self.emit_quads(list, &quads, x, baseline, color, GlyphVariant::Plain);
    }

    /// Draws an icon from the icon font with its bitmap centered in `rect`. `size` is the font
    /// size in logical px (Lucide icons are drawn in a square of that size).
    pub fn draw_icon(
        &mut self,
        list: &mut DisplayList,
        icon: char,
        rect: Rect,
        size: f32,
        color: Color,
    ) {
        self.draw_icon_variant(list, icon, rect, size, color, GlyphVariant::Plain);
    }

    /// Like [`draw_icon`](Self::draw_icon), over the text shadow (see
    /// [`draw_shadowed`](Self::draw_shadowed)).
    pub fn draw_icon_shadowed(
        &mut self,
        list: &mut DisplayList,
        icon: char,
        rect: Rect,
        size: f32,
        color: Color,
        shadow: f32,
    ) {
        let opacity = shadow;
        for variant in [GlyphVariant::Shadow] {
            let Some(shadow) = variant.shadow() else {
                continue;
            };
            if shadow.color.a == 0 || opacity <= 0.0 {
                continue;
            }
            let rect = rect.translate(shadow.offset_x, shadow.offset_y);
            self.draw_icon_variant(list, icon, rect, size, fade(shadow.color, opacity), variant);
        }
        self.draw_icon_variant(list, icon, rect, size, color, GlyphVariant::Plain);
    }

    fn draw_icon_variant(
        &mut self,
        list: &mut DisplayList,
        icon: char,
        rect: Rect,
        size: f32,
        color: Color,
        variant: GlyphVariant,
    ) {
        let scale = self.scale;
        let glyph = self.icons.lookup_glyph_index(icon);
        if glyph == 0 {
            return;
        }
        let size4 = (size * scale * 4.0).round() as u32;
        let key = GlyphKey {
            font: FontId::Icons,
            glyph,
            size4,
            variant,
        };
        let Some(entry) = self.glyph(key) else { return };
        let Some(slot) = entry.slot else { return };
        // Centered on the plain icon's bitmap, so the shadow sits where the icon does.
        let plain = if variant == GlyphVariant::Plain {
            entry
        } else {
            let Some(plain) = self.glyph(GlyphKey {
                variant: GlyphVariant::Plain,
                ..key
            }) else {
                return;
            };
            plain
        };
        let Some(plain_slot) = plain.slot else { return };
        let factor = entry.factor as f32;
        let (center_x, center_y) = rect.center();
        let plain_left = (center_x * scale - plain_slot.width as f32 / 2.0).round();
        let plain_top = (center_y * scale - plain_slot.height as f32 / 2.0).round();
        let left = plain_left + (entry.left - plain.left) as f32;
        let top = plain_top + plain_slot.height as f32 + (plain.bottom - entry.bottom) as f32
            - slot.height as f32 * factor;
        let (aw, ah) = (self.atlas.width() as f32, self.atlas.height() as f32);
        list.glyph(
            Rect::new(
                left / scale,
                top / scale,
                slot.width as f32 * factor / scale,
                slot.height as f32 * factor / scale,
            ),
            Rect::new(
                slot.x as f32 / aw,
                slot.y as f32 / ah,
                slot.width as f32 / aw,
                slot.height as f32 / ah,
            ),
            color,
        );
    }

    fn face_index(&self, weight: u16) -> usize {
        // Nearest weight; the heavier face wins a tie.
        self.faces
            .iter()
            .enumerate()
            .rev()
            .min_by_key(|(_, (w, _))| w.abs_diff(weight))
            .map(|(i, _)| i)
            .expect("there are text faces")
    }

    fn font(&self, id: FontId) -> &Font {
        match id {
            FontId::Text(i) => &self.faces[usize::from(i)].1,
            FontId::Script(i) => &self.scripts[usize::from(i)],
            FontId::Icons => &self.icons,
            FontId::Fallback(i) => self.fallback.font(usize::from(i)),
        }
    }

    fn resolve(&mut self, c: char, weight: u16) -> Resolved {
        if ('\u{e000}'..='\u{f8ff}').contains(&c) {
            let glyph = self.icons.lookup_glyph_index(c);
            if glyph != 0 {
                return Resolved {
                    font: FontId::Icons,
                    glyph,
                };
            }
        }
        let face = self.face_index(weight);
        let glyph = self.faces[face].1.lookup_glyph_index(c);
        if glyph != 0 {
            return Resolved {
                font: FontId::Text(face as u8),
                glyph,
            };
        }
        // Cyrillic comes from the embedded companion of the same weight, so it matches the
        // Latin next to it on every device (the system fonts are regular-only or variable).
        let glyph = self.scripts[face].lookup_glyph_index(c);
        if glyph != 0 {
            return Resolved {
                font: FontId::Script(face as u8),
                glyph,
            };
        }
        if let Some(index) = self.fallback.find(c) {
            let glyph = self.fallback.font(index).lookup_glyph_index(c);
            if glyph != 0 {
                return Resolved {
                    font: FontId::Fallback(index as u16),
                    glyph,
                };
            }
        }
        // The font's own "missing glyph" shape.
        Resolved {
            font: FontId::Text(face as u8),
            glyph: 0,
        }
    }

    /// Walks the text calling `emit(key, pen_x, advance)` per glyph (device px) and
    /// returns the total width and the number of glyphs.
    fn pen_positions(
        &mut self,
        text: &str,
        style: &TextStyle,
        mut emit: impl FnMut(GlyphKey, f32, f32),
    ) -> (f32, usize) {
        let px = style.size * self.scale;
        let size4 = (px * 4.0).round() as u32;
        let spacing = style.letter_spacing * self.scale;
        let mut pen = 0.0f32;
        let mut previous: Option<Resolved> = None;
        let mut count = 0;
        for c in text.chars() {
            let resolved = self.resolve(c, style.weight);
            let font = self.font(resolved.font);
            if let Some(prev) = previous.filter(|p| p.font == resolved.font) {
                if let Some(kern) = font.horizontal_kern_indexed(prev.glyph, resolved.glyph, px) {
                    pen += kern;
                }
            }
            let advance = font.metrics_indexed(resolved.glyph, px).advance_width;
            emit(
                GlyphKey {
                    font: resolved.font,
                    glyph: resolved.glyph,
                    size4,
                    variant: GlyphVariant::Plain,
                },
                pen,
                advance,
            );
            pen += advance + spacing;
            previous = Some(resolved);
            count += 1;
        }
        (pen, count)
    }

    /// Looks up or rasterizes a glyph, rebuilding the atlas when it is full.
    fn glyph(&mut self, key: GlyphKey) -> Option<GlyphEntry> {
        self.used.insert(key);
        if let Some(entry) = self.cache.get(&key) {
            return Some(*entry);
        }
        if let Some(entry) = self.rasterize(key) {
            self.cache.insert(key, entry);
            return Some(entry);
        }
        // The atlas is full at its maximum size: start over with the glyphs of this frame.
        self.rebuild();
        let entry = self.rasterize(key)?;
        self.cache.insert(key, entry);
        Some(entry)
    }

    fn rasterize(&mut self, key: GlyphKey) -> Option<GlyphEntry> {
        let raster = self.raster_glyph(key);
        self.place(raster)
    }

    /// Puts a bitmap in the atlas (`None` when it is full).
    fn place(&mut self, raster: Raster) -> Option<GlyphEntry> {
        let slot = if raster.width == 0 || raster.height == 0 {
            None
        } else {
            Some(
                self.atlas
                    .insert(raster.width, raster.height, &raster.bitmap)?,
            )
        };
        Some(GlyphEntry {
            slot,
            left: raster.left,
            bottom: raster.bottom,
            factor: raster.factor,
        })
    }

    /// The bitmap of a glyph or of its shadow, not yet in the atlas.
    fn raster_glyph(&mut self, key: GlyphKey) -> Raster {
        let px = key.size4 as f32 / 4.0;
        let (metrics, mut bitmap) = self.font(key.font).rasterize_indexed(key.glyph, px);
        let (mut width, mut height) = (metrics.width as u32, metrics.height as u32);
        let (mut left, mut bottom) = (metrics.xmin, metrics.ymin);
        if key.font == FontId::Icons && width > 0 && height > 0 {
            // The icons' edges get the theme's softness, like every shape (the text stays as is).
            bitmap = soften(&bitmap, width, height, crate::theme::vars::EDGE_SOFTNESS);
            (width, height, left, bottom) = (width + 2, height + 2, left - 1, bottom - 1);
        }
        let mut factor = 1;
        if let Some(token) = key.variant.shadow() {
            if width > 0 && height > 0 {
                // CSS blur radius is twice the Gaussian's standard deviation.
                let sigma = token.blur / 2.0 * self.scale;
                factor = GlyphVariant::factor_for(sigma);
                let spread = (token.spread * self.scale).round().max(0.0) as u32;
                let blurred = shadow::blur(&bitmap, width, height, sigma, spread, factor);
                left -= blurred.grow_left;
                bottom -= blurred.grow_bottom;
                (width, height, bitmap) = (blurred.width, blurred.height, blurred.bitmap);
            }
        }
        Raster {
            width,
            height,
            bitmap,
            left,
            bottom,
            factor,
        }
    }

    /// The share of the atlas' maximum area (`MAX_WIDTH` x `MAX_HEIGHT`) the shadow layers of the
    /// glyphs drawn in the last frame take (the cache keeps older ones until the atlas is full,
    /// and a rebuild keeps only these).
    pub fn shadow_fraction(&self) -> f32 {
        self.variant_fraction(GlyphVariant::Shadow)
    }

    /// The share of the atlas' maximum area the glyphs of `variant` drawn in the last frame take
    /// (with the atlas' padding).
    pub fn variant_fraction(&self, variant: GlyphVariant) -> f32 {
        let glyphs = self
            .used
            .iter()
            .filter(|key| key.variant == variant)
            .filter_map(|key| self.cache.get(key)?.slot);
        let runs = self
            .runs_used
            .iter()
            .filter(|key| key.variant == variant)
            .filter_map(|key| self.runs.get(key)?.slot);
        let area: u64 = glyphs
            .chain(runs)
            .map(|slot| u64::from(slot.width + 1) * u64::from(slot.height + 1))
            .sum();
        area as f32 / (MAX_WIDTH as f32 * MAX_HEIGHT as f32)
    }

    fn rebuild(&mut self) {
        self.atlas = Atlas::new();
        self.cache.clear();
        self.runs.clear();
        self.invalidated = true;
        // Everything this frame drew, placed from the tallest down: shelf packing fills the atlas
        // far better that way than in the (random) order of the sets, so the new atlas does not
        // start almost full and need a rebuild again a few frames later.
        let mut rasters: Vec<(Result<GlyphKey, RunKey>, Raster)> = Vec::new();
        let keys: Vec<GlyphKey> = self.used.iter().copied().collect();
        for key in keys {
            let raster = self.raster_glyph(key);
            rasters.push((Ok(key), raster));
        }
        let runs: Vec<RunKey> = self.runs_used.iter().cloned().collect();
        for key in runs {
            if let Some(raster) = self.raster_run(&key) {
                rasters.push((Err(key), raster));
            }
        }
        rasters.sort_by_key(|r| std::cmp::Reverse((r.1.height, r.1.width)));
        for (key, raster) in rasters {
            let Some(entry) = self.place(raster) else {
                continue;
            };
            match key {
                Ok(key) => {
                    self.cache.insert(key, entry);
                }
                Err(key) => {
                    self.runs.insert(key, entry);
                }
            }
        }
    }

    /// Looks up or makes a text's shadow layer, rebuilding the atlas when it is full.
    fn run(&mut self, key: RunKey) -> Option<GlyphEntry> {
        self.runs_used.insert(key.clone());
        if let Some(entry) = self.runs.get(&key) {
            return Some(*entry);
        }
        if let Some(entry) = self.rasterize_run(&key) {
            self.runs.insert(key, entry);
            return Some(entry);
        }
        self.rebuild();
        let entry = self.rasterize_run(&key)?;
        self.runs.insert(key, entry);
        Some(entry)
    }

    /// The shadow layer of a whole text: its glyphs composed into one coverage bitmap (the
    /// highest coverage where they meet, so nothing adds up), then blurred once.
    fn rasterize_run(&mut self, key: &RunKey) -> Option<GlyphEntry> {
        let raster = self.raster_run(key)?;
        self.place(raster)
    }

    /// The bitmap of a text's shadow layer, not yet in the atlas.
    fn raster_run(&mut self, key: &RunKey) -> Option<Raster> {
        let token = key.variant.shadow()?;
        let style = TextStyle {
            size: f32::from_bits(key.size),
            weight: key.weight,
            letter_spacing: f32::from_bits(key.spacing),
        };
        let mut pens = Vec::new();
        self.pen_positions(&key.text, &style, |glyph, pen, _| pens.push((glyph, pen)));
        // (x, top relative to the baseline, width, height, bitmap), device px, y down.
        let mut parts = Vec::with_capacity(pens.len());
        for (glyph, pen) in pens {
            let px = glyph.size4 as f32 / 4.0;
            let (metrics, bitmap) = self.font(glyph.font).rasterize_indexed(glyph.glyph, px);
            if metrics.width == 0 || metrics.height == 0 {
                continue;
            }
            let x = pen.round() as i32 + metrics.xmin;
            let top = -(metrics.ymin + metrics.height as i32);
            parts.push((x, top, metrics.width as i32, metrics.height as i32, bitmap));
        }
        if parts.is_empty() {
            return Some(Raster {
                width: 0,
                height: 0,
                bitmap: Vec::new(),
                left: 0,
                bottom: 0,
                factor: 1,
            });
        }
        let min_x = parts.iter().map(|p| p.0).min()?;
        let min_y = parts.iter().map(|p| p.1).min()?;
        let max_x = parts.iter().map(|p| p.0 + p.2).max()?;
        let max_y = parts.iter().map(|p| p.1 + p.3).max()?;
        let (w, h) = ((max_x - min_x) as usize, (max_y - min_y) as usize);
        let mut canvas = vec![0u8; w * h];
        for (x, top, gw, gh, bitmap) in &parts {
            let (ox, oy) = ((x - min_x) as usize, (top - min_y) as usize);
            for row in 0..*gh as usize {
                for col in 0..*gw as usize {
                    let cell = &mut canvas[(oy + row) * w + ox + col];
                    *cell = (*cell).max(bitmap[row * *gw as usize + col]);
                }
            }
        }
        let sigma = token.blur / 2.0 * self.scale;
        let factor = GlyphVariant::factor_for(sigma);
        let spread = (token.spread * self.scale).round().max(0.0) as u32;
        let blurred = shadow::blur(&canvas, w as u32, h as u32, sigma, spread, factor);
        Some(Raster {
            width: blurred.width,
            height: blurred.height,
            bitmap: blurred.bitmap,
            left: min_x - blurred.grow_left,
            bottom: -max_y - blurred.grow_bottom,
            factor,
        })
    }
}

/// `color` with its alpha scaled by `opacity` (0..1).
fn fade(color: Color, opacity: f32) -> Color {
    Color {
        a: (f32::from(color.a) * opacity.clamp(0.0, 1.0)).round() as u8,
        ..color
    }
}

/// Widens the antialiased edge of a coverage bitmap to `softness` pixels, the ramp the shaders give
/// every shape: a 3-tap filter `[a, 1 - 2a, a]` across and down, whose spread added to the one pixel
/// of the rasterizer's own ramp makes `softness` (variances `1/12 + 2a = softness² / 12`). The
/// bitmap grows by one pixel on every side for the spread.
fn soften(bitmap: &[u8], width: u32, height: u32, softness: f32) -> Vec<u8> {
    let a = ((softness * softness - 1.0) / 24.0).clamp(0.0, 1.0 / 3.0);
    let (w, h) = (width as usize + 2, height as usize + 2);
    let mut padded = vec![0.0f32; w * h];
    for y in 0..height as usize {
        for x in 0..width as usize {
            padded[(y + 1) * w + x + 1] = f32::from(bitmap[y * width as usize + x]);
        }
    }
    let at = |v: &[f32], x: usize, y: usize, dx: isize, dy: isize| {
        let (x, y) = (x as isize + dx, y as isize + dy);
        if x < 0 || y < 0 || x >= w as isize || y >= h as isize {
            0.0
        } else {
            v[y as usize * w + x as usize]
        }
    };
    let mut across = vec![0.0f32; w * h];
    for y in 0..h {
        for x in 0..w {
            across[y * w + x] = a * at(&padded, x, y, -1, 0)
                + (1.0 - 2.0 * a) * at(&padded, x, y, 0, 0)
                + a * at(&padded, x, y, 1, 0);
        }
    }
    let mut out = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            let v = a * at(&across, x, y, 0, -1)
                + (1.0 - 2.0 * a) * at(&across, x, y, 0, 0)
                + a * at(&across, x, y, 0, 1);
            out.push(v.round().clamp(0.0, 255.0) as u8);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::Cmd;
    use crate::theme::Color;

    const BODY: TextStyle = TextStyle::new(20.0, 500);

    fn glyph_quads(list: &DisplayList) -> Vec<(Rect, Rect)> {
        list.cmds()
            .iter()
            .filter_map(|c| match c {
                Cmd::Glyph(g) => Some((g.dest, g.uv)),
                _ => None,
            })
            .collect()
    }

    fn glyph_cmds(list: &DisplayList) -> Vec<(Rect, Rect, Color)> {
        list.cmds()
            .iter()
            .filter_map(|c| match c {
                Cmd::Glyph(g) => Some((g.dest, g.uv, g.color)),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn shadowed_text_draws_one_shadow_for_the_whole_text() {
        let mut engine = TextEngine::new(1.5);
        let mut list = DisplayList::new();
        engine.begin_frame();
        let white = Color::rgb(0xF1, 0xF4, 0xF9);
        let half_white = Color { a: 128, ..white };
        engine.draw_shadowed(&mut list, "Lume", 10.0, 100.0, &BODY, half_white, 0.5);
        let cmds = glyph_cmds(&list);
        assert_eq!(cmds.len(), 1 + 4, "one shadow, then the 4 letters");
        let token = crate::theme::vars::TEXT_SHADOW;
        let half = |c: Color| Color {
            a: (f32::from(c.a) * 0.5).round() as u8,
            ..c
        };
        assert_eq!(cmds[0].2, half(token.color));
        assert!(cmds[1..].iter().all(|c| c.2 == half_white));
        // The ink of the whole word.
        let ink = cmds[1..].iter().fold(cmds[1].0, |a, c| {
            let r = c.0;
            let (x0, y0) = (a.x.min(r.x), a.y.min(r.y));
            Rect::new(
                x0,
                y0,
                a.right().max(r.right()) - x0,
                a.bottom().max(r.bottom()) - y0,
            )
        });
        let atlas = (
            engine.atlas().width() as f32,
            engine.atlas().height() as f32,
        );
        {
            let (dest, uv, _) = cmds[0];
            // Stored smaller, by the factor its blur allows, and stretched back.
            let factor = GlyphVariant::factor_for(token.blur / 2.0 * 1.5) as f32;
            assert!(factor > 1.0);
            assert!((dest.w * 1.5 - uv.w * atlas.0 * factor).abs() < 1e-2);
            // Around the whole word, with a margin of 4 sigma, lower by about the token's offset
            // (up to a texel of rounding on the right and at the bottom).
            assert!(dest.x < ink.x && dest.right() > ink.right());
            assert!(dest.y < ink.y && dest.bottom() > ink.bottom());
            let margin = ink.x - dest.x;
            assert!(
                margin * 1.5 >= 4.0 * token.blur / 2.0 * 1.5 - 1.0,
                "margin {margin}"
            );
            let shift = dest.center().1 - ink.center().1;
            assert!(
                (shift - token.offset_y).abs() <= 1.0 + factor / 1.5,
                "shift {shift}"
            );
        }
        // Drawn again, the same layers come from the cache.
        let cached = engine.cached_glyphs();
        engine.draw_shadowed(&mut list, "Lume", 10.0, 140.0, &BODY, half_white, 0.5);
        assert_eq!(engine.cached_glyphs(), cached);
        assert!(!engine.end_frame());
    }

    #[test]
    fn shadowed_icons_center_their_layers_on_the_icon() {
        let mut engine = TextEngine::new(1.5);
        let mut list = DisplayList::new();
        engine.begin_frame();
        let rect = Rect::new(100.0, 20.0, 40.0, 40.0);
        engine.draw_icon_shadowed(
            &mut list,
            crate::icons::SETTINGS,
            rect,
            24.0,
            Color::WHITE,
            1.0,
        );
        let cmds = glyph_cmds(&list);
        assert_eq!(cmds.len(), 2);
        let icon = cmds[1].0;
        {
            let token = crate::theme::vars::TEXT_SHADOW;
            let layer = cmds[0].0;
            let dx = layer.center().0 - icon.center().0;
            let dy = layer.center().1 - icon.center().1;
            // Up to a texel of rounding on the right and at the bottom (see the test above).
            let factor = GlyphVariant::factor_for(token.blur / 2.0 * 1.5) as f32;
            let slack = 1.0 + factor / 1.5;
            assert!(
                dx.abs() <= slack && (dy - token.offset_y).abs() <= slack,
                "{dx} {dy}"
            );
        }
    }

    #[test]
    fn measure_grows_with_text_and_size() {
        let mut engine = TextEngine::new(1.0);
        let short = engine.measure("lume", &BODY);
        let long = engine.measure("lume launcher", &BODY);
        let big = engine.measure("lume", &TextStyle::new(40.0, 500));
        assert!(short > 20.0 && long > short);
        assert!(
            (big / short - 2.0).abs() < 0.05,
            "doubling the size doubles the width ({big} vs {short})"
        );
        assert_eq!(engine.measure("", &BODY), 0.0);
    }

    #[test]
    fn measure_does_not_touch_the_atlas() {
        let mut engine = TextEngine::new(1.0);
        engine.measure("Documentários para maratonar", &BODY);
        assert_eq!(engine.cached_glyphs(), 0);
    }

    #[test]
    fn kerning_tightens_classic_pairs() {
        let mut engine = TextEngine::new(2.0);
        let style = TextStyle::new(40.0, 700);
        let pair = engine.measure("AV", &style);
        let separate = engine.measure("A", &style) + engine.measure("V", &style);
        assert!(pair < separate - 0.5, "AV measures {pair}, A+V {separate}");
    }

    #[test]
    fn letter_spacing_adds_per_glyph() {
        let mut engine = TextEngine::new(1.0);
        let base = engine.measure("abcd", &BODY);
        let spaced = engine.measure(
            "abcd",
            &TextStyle {
                letter_spacing: 2.0,
                ..BODY
            },
        );
        assert!((spaced - base - 8.0).abs() < 1e-3);
    }

    #[test]
    fn heavier_weights_are_wider() {
        let mut engine = TextEngine::new(1.0);
        let medium = engine.measure("Netflix", &TextStyle::new(22.0, 500));
        let extra = engine.measure("Netflix", &TextStyle::new(22.0, 800));
        assert!(extra > medium);
    }

    #[test]
    fn drawing_adds_glyphs_on_demand_and_reuses_them() {
        let mut engine = TextEngine::new(1.0);
        let mut list = DisplayList::new();
        engine.begin_frame();
        engine.draw(&mut list, "Hello", 10.0, 100.0, &BODY, Color::WHITE);
        // H, e, l, o: "l" repeats.
        assert_eq!(engine.cached_glyphs(), 4);
        assert_eq!(glyph_quads(&list).len(), 5);
        engine.draw(&mut list, "Hello", 10.0, 140.0, &BODY, Color::WHITE);
        assert_eq!(engine.cached_glyphs(), 4, "the second draw uses the cache");
        assert!(!engine.end_frame());
    }

    #[test]
    fn spaces_have_no_quad_but_advance_the_pen() {
        let mut engine = TextEngine::new(1.0);
        let mut list = DisplayList::new();
        engine.draw(&mut list, "a b", 0.0, 50.0, &BODY, Color::WHITE);
        let quads = glyph_quads(&list);
        assert_eq!(quads.len(), 2);
        assert!(quads[1].0.x - quads[0].0.right() > 3.0);
    }

    #[test]
    fn glyphs_sit_on_the_baseline() {
        let mut engine = TextEngine::new(1.0);
        let mut list = DisplayList::new();
        engine.draw(
            &mut list,
            "H",
            0.0,
            100.0,
            &TextStyle::new(40.0, 700),
            Color::WHITE,
        );
        let (dest, _) = glyph_quads(&list)[0];
        // Capital H stands on the baseline and is about as tall as the cap height.
        assert!(
            (dest.bottom() - 100.0).abs() < 1.0,
            "bottom is {}",
            dest.bottom()
        );
        let cap = engine.metrics(&TextStyle::new(40.0, 700)).cap_height;
        assert!(
            (dest.h - cap).abs() < 1.5 && (cap - 0.745 * 40.0).abs() < 1.5,
            "h={} cap={cap}",
            dest.h
        );
    }

    #[test]
    fn quads_are_pixel_aligned_at_any_scale() {
        for scale in [1.0, 1.5, 0.75] {
            let mut engine = TextEngine::new(scale);
            let mut list = DisplayList::new();
            engine.draw(&mut list, "Prime Video", 13.3, 77.7, &BODY, Color::WHITE);
            for (dest, _) in glyph_quads(&list) {
                for v in [
                    dest.x * scale,
                    dest.y * scale,
                    dest.w * scale,
                    dest.h * scale,
                ] {
                    assert!(
                        (v - v.round()).abs() < 1e-3,
                        "scale {scale}: {v} is not a whole pixel"
                    );
                }
            }
        }
    }

    #[test]
    fn uv_rectangles_match_the_atlas_bitmap() {
        let mut engine = TextEngine::new(1.0);
        let mut list = DisplayList::new();
        engine.draw(
            &mut list,
            "W",
            0.0,
            50.0,
            &TextStyle::new(30.0, 700),
            Color::WHITE,
        );
        let (dest, uv) = glyph_quads(&list)[0];
        let atlas = engine.atlas();
        assert!((uv.w * atlas.width() as f32 - dest.w).abs() < 1e-3);
        assert!((uv.h * atlas.height() as f32 - dest.h).abs() < 1e-3);
        // The covered texels hold glyph pixels.
        let slot = Slot {
            x: (uv.x * atlas.width() as f32).round() as u32,
            y: (uv.y * atlas.height() as f32).round() as u32,
            width: dest.w as u32,
            height: dest.h as u32,
        };
        assert!(atlas.region_pixels(slot).iter().any(|&p| p > 200));
    }

    #[test]
    fn ellipsize_keeps_text_that_fits() {
        let mut engine = TextEngine::new(1.0);
        let width = engine.measure("Netflix", &BODY);
        assert_eq!(engine.ellipsize("Netflix", &BODY, width + 1.0), "Netflix");
    }

    #[test]
    fn ellipsize_truncates_with_an_ellipsis_that_fits() {
        let mut engine = TextEngine::new(1.0);
        let text = "The Mandalorian: Season Three Behind The Scenes";
        for max in [60.0, 120.0, 200.0, 300.0] {
            let out = engine.ellipsize(text, &BODY, max).into_owned();
            assert!(out.ends_with('…'), "{out:?}");
            assert!(out.len() < text.len());
            assert!(
                engine.measure(&out, &BODY) <= max,
                "{out:?} is wider than {max}"
            );
        }
        // It keeps as much as possible: one more character would not fit.
        let out = engine.ellipsize(text, &BODY, 200.0).into_owned();
        let kept = out.trim_end_matches('…').chars().count();
        let longer: String = text.chars().take(kept + 1).collect::<String>() + "…";
        assert!(engine.measure(&longer, &BODY) > 200.0);
    }

    #[test]
    fn ellipsize_gives_up_when_even_the_ellipsis_does_not_fit() {
        let mut engine = TextEngine::new(1.0);
        assert_eq!(engine.ellipsize("Netflix", &BODY, 3.0), "");
    }

    #[test]
    fn ellipsize_handles_multibyte_text() {
        let mut engine = TextEngine::new(1.0);
        let out = engine
            .ellipsize("Configurações avançadas do sistema", &BODY, 150.0)
            .into_owned();
        assert!(out.ends_with('…') && engine.measure(&out, &BODY) <= 150.0);
    }

    #[test]
    fn ellipsize_single_pass_matches_exact_boundaries() {
        let mut engine = TextEngine::new(1.0);
        let text = "Hello world";
        let full_width = engine.measure(text, &BODY);

        // Fits exactly -> Cow::Borrowed
        let res = engine.ellipsize(text, &BODY, full_width);
        assert!(matches!(res, Cow::Borrowed(_)));
        assert_eq!(res, "Hello world");

        // Long string truncated with ellipsis -> engine.measure <= max_width
        let long = "Um Aplicativo Muito Longo Para Caber No Retângulo";
        let res_long = engine.ellipsize(long, &BODY, 120.0);
        assert!(engine.measure(&res_long, &BODY) <= 120.0);
        assert!(res_long.ends_with('…'));

        // Trailing whitespace before ellipsis is trimmed ("Hello world" -> "Hello…")
        let hello_w = engine.measure("Hello", &BODY);
        let ellipsis_w = engine.measure("…", &BODY);
        let res_trimmed = engine.ellipsize("Hello world", &BODY, hello_w + ellipsis_w + 1.0);
        assert_eq!(res_trimmed, "Hello…");
        assert_ne!(res_trimmed, "Hello …");
    }

    #[test]
    fn draw_line_aligns_inside_the_rect() {
        let mut engine = TextEngine::new(1.0);
        let rect = Rect::new(100.0, 100.0, 300.0, 40.0);
        let width = engine.measure("Apps", &BODY);
        let mut first_x = |align| {
            let mut list = DisplayList::new();
            engine.draw_line(&mut list, "Apps", rect, align, &BODY, Color::WHITE);
            glyph_quads(&list)[0].0.x
        };
        let (start, center, end) = (
            first_x(Align::Start),
            first_x(Align::Center),
            first_x(Align::End),
        );
        assert!((start - 100.0).abs() < 3.0);
        assert!((center - (100.0 + (300.0 - width) / 2.0)).abs() < 3.0);
        assert!((end - (400.0 - width)).abs() < 4.0);
    }

    #[test]
    fn draw_line_centers_capitals_vertically() {
        let mut engine = TextEngine::new(1.0);
        let rect = Rect::new(0.0, 100.0, 300.0, 60.0);
        let mut list = DisplayList::new();
        engine.draw_line(
            &mut list,
            "H",
            rect,
            Align::Start,
            &TextStyle::new(30.0, 700),
            Color::WHITE,
        );
        let (dest, _) = glyph_quads(&list)[0];
        assert!(
            (dest.center().1 - 130.0).abs() < 1.5,
            "center is {}",
            dest.center().1
        );
    }

    #[test]
    fn icons_are_drawn_from_the_icon_font() {
        let mut engine = TextEngine::new(1.0);
        let mut list = DisplayList::new();
        engine.draw(
            &mut list,
            &crate::icons::SETTINGS.to_string(),
            0.0,
            40.0,
            &TextStyle::new(24.0, 500),
            Color::WHITE,
        );
        let quads = glyph_quads(&list);
        assert_eq!(quads.len(), 1);
        assert!(quads[0].0.w > 10.0, "the gear icon has a visible size");
    }

    #[test]
    fn soften_spreads_the_edge_by_the_theme_softness_and_keeps_the_ink() {
        // A hard 4x4 square of full coverage in a 6x6 bitmap.
        let mut square = vec![0u8; 36];
        for y in 1..5 {
            for x in 1..5 {
                square[y * 6 + x] = 255;
            }
        }
        let soft = soften(&square, 6, 6, 1.5);
        assert_eq!(soft.len(), 8 * 8, "one more pixel on every side");
        // The ink is the same (within rounding), spread over a wider edge.
        let ink = |b: &[u8]| b.iter().map(|&v| u32::from(v)).sum::<u32>();
        assert!(ink(&soft).abs_diff(ink(&square)) <= 64);
        let partial = |b: &[u8]| b.iter().filter(|&&v| v > 0 && v < 255).count();
        assert!(partial(&soft) > partial(&square));
        // The middle stays fully covered and the new border stays empty.
        assert_eq!(soft[4 * 8 + 4], 255);
        assert!(soft[..8].iter().all(|&v| v == 0));
        // With a ramp of 1 pixel, the rasterizer's own, nothing changes.
        assert_eq!(&soften(&square, 6, 6, 1.0)[9..15], &[0, 0, 0, 0, 0, 0]);
    }

    #[test]
    fn icons_are_softened_and_text_is_not() {
        let mut engine = TextEngine::new(1.5);
        let style = TextStyle::new(22.0, 500);
        let icon = engine
            .glyph(GlyphKey {
                font: FontId::Icons,
                glyph: engine.icons.lookup_glyph_index(crate::icons::SETTINGS),
                size4: (22.0 * 1.5 * 4.0) as u32,
                variant: GlyphVariant::Plain,
            })
            .and_then(|e| e.slot)
            .unwrap();
        let (metrics, _) = engine.icons.rasterize_indexed(
            engine.icons.lookup_glyph_index(crate::icons::SETTINGS),
            33.0,
        );
        assert_eq!(icon.width, metrics.width as u32 + 2);
        let mut list = DisplayList::new();
        engine.draw(&mut list, "H", 0.0, 40.0, &style, Color::WHITE);
        let face = engine.face_index(500);
        let h = engine.faces[face].1.lookup_glyph_index('H');
        let (text_metrics, _) = engine.faces[face].1.rasterize_indexed(h, 33.0);
        let quad = glyph_quads(&list)[0].0;
        assert_eq!((quad.w * 1.5).round() as usize, text_metrics.width);
    }

    #[test]
    fn icons_are_centered_in_their_rect() {
        let mut engine = TextEngine::new(1.0);
        for icon in [
            crate::icons::SETTINGS,
            crate::icons::CHEVRON_UP,
            crate::icons::TRASH,
            crate::icons::PLUS,
        ] {
            let mut list = DisplayList::new();
            let rect = Rect::new(100.0, 200.0, 48.0, 48.0);
            engine.draw_icon(&mut list, icon, rect, 22.0, Color::WHITE);
            let quads = glyph_quads(&list);
            assert_eq!(quads.len(), 1, "{icon:?}");
            let (dest, _) = quads[0];
            assert!(
                (dest.center().0 - 124.0).abs() <= 0.6 && (dest.center().1 - 224.0).abs() <= 0.6,
                "{icon:?} at {dest:?}"
            );
        }
    }

    /// A fallback that records every character it is asked for and has none.
    struct Recording(std::rc::Rc<std::cell::RefCell<String>>);

    impl FallbackFonts for Recording {
        fn find(&mut self, c: char) -> Option<usize> {
            self.0.borrow_mut().push(c);
            None
        }
        fn font(&self, _index: usize) -> &Font {
            unreachable!()
        }
        fn release(&mut self) {}
    }

    #[test]
    fn cyrillic_comes_from_the_embedded_companion_of_the_requested_weight() {
        let asked = std::rc::Rc::new(std::cell::RefCell::new(String::new()));
        let mut engine = TextEngine::with_fallback(1.0, Box::new(Recording(asked.clone())));
        for (index, weight) in [(0u8, 500), (1, 700), (2, 800)] {
            let cyrillic = engine.resolve('Я', weight);
            assert_eq!(cyrillic.font, FontId::Script(index), "weight {weight}");
            assert_ne!(cyrillic.glyph, 0);
            assert_eq!(engine.resolve('L', weight).font, FontId::Text(index));
        }
        engine.measure("О Lume, Ёлка, Ґанок №5", &BODY);
        assert_eq!(
            asked.borrow().as_str(),
            "",
            "the system fonts are not asked"
        );
        engine.measure("日", &BODY);
        assert_eq!(
            asked.borrow().as_str(),
            "日",
            "other scripts still go to them"
        );
    }

    #[test]
    fn cyrillic_keeps_the_vertical_metrics_and_kerns_only_within_its_font() {
        let mut engine = TextEngine::new(1.0);
        let style = TextStyle::new(22.0, 800);
        let before = engine.metrics(&style);
        // Width of a mixed line is the sum of its parts: no kerning across the two fonts.
        let (cyr, lat) = (engine.measure("О", &style), engine.measure("Lume", &style));
        assert!((engine.measure("ОLume", &style) - (cyr + lat)).abs() < 0.01);
        assert_eq!(engine.metrics(&style), before);
        // The Cyrillic sits on the same baseline as the Latin: its bottom is near it.
        let mut list = DisplayList::new();
        engine.draw(&mut list, "НH", 0.0, 50.0, &style, Color::WHITE);
        let quads = glyph_quads(&list);
        let bottoms: Vec<f32> = quads.iter().map(|(d, _)| d.y + d.h).collect();
        assert!((bottoms[0] - bottoms[1]).abs() <= 1.0, "{bottoms:?}");
        let heights: Vec<f32> = quads.iter().map(|(d, _)| d.h).collect();
        assert!(
            (heights[0] - heights[1]).abs() <= 1.5,
            "cap heights {heights:?}"
        );
    }

    #[test]
    fn missing_characters_fall_back_to_the_font_missing_glyph() {
        let mut engine = TextEngine::new(1.0);
        let mut list = DisplayList::new();
        // CJK is in no embedded font.
        engine.draw(&mut list, "Яблоко 日本", 0.0, 40.0, &BODY, Color::WHITE);
        assert!(
            !glyph_quads(&list).is_empty(),
            "something is drawn, and nothing panics"
        );
        assert!(engine.measure("Яблоко", &BODY) > 20.0);
    }

    #[test]
    fn changing_the_scale_discards_the_cache() {
        let mut engine = TextEngine::new(1.0);
        let mut list = DisplayList::new();
        engine.draw(&mut list, "lume", 0.0, 40.0, &BODY, Color::WHITE);
        assert!(engine.cached_glyphs() > 0);
        engine.set_scale(1.5);
        assert_eq!(engine.cached_glyphs(), 0);
        assert_eq!(
            engine.take_updates(),
            [Update::Full {
                width: 512,
                height: 256
            }]
        );
    }

    #[test]
    fn a_full_atlas_is_rebuilt_with_the_visible_glyphs() {
        let mut engine = TextEngine::new(1.0);
        // Fill the atlas with ever larger glyphs, one size per frame.
        let sample = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";
        let mut list = DisplayList::new();
        let mut size = 30.0;
        let mut cached_before = 0;
        loop {
            engine.begin_frame();
            list.clear();
            cached_before = engine.cached_glyphs().max(cached_before);
            engine.draw(
                &mut list,
                sample,
                0.0,
                100.0,
                &TextStyle::new(size, 700),
                Color::WHITE,
            );
            if engine.end_frame() {
                break;
            }
            size += 1.0;
            assert!(size < 400.0, "the atlas never filled up");
        }
        // The rebuild kept only the glyphs of the frame that overflowed.
        assert!(
            engine.cached_glyphs() <= 52,
            "{} glyphs kept",
            engine.cached_glyphs()
        );
        assert!(engine.cached_glyphs() < cached_before);
        assert!(matches!(
            engine.take_updates().first(),
            Some(Update::Full { .. })
        ));

        // The next frame, built again as end_frame asked, draws everything.
        engine.begin_frame();
        list.clear();
        engine.draw(
            &mut list,
            sample,
            0.0,
            100.0,
            &TextStyle::new(size, 700),
            Color::WHITE,
        );
        assert!(!engine.end_frame(), "the second pass fits");
        assert_eq!(glyph_quads(&list).len(), 52);
        assert!(engine.atlas().width() <= MAX_WIDTH && engine.atlas().height() <= MAX_HEIGHT);
    }

    #[test]
    fn release_frees_the_atlas() {
        let mut engine = TextEngine::new(1.0);
        let mut list = DisplayList::new();
        engine.draw(&mut list, "lume", 0.0, 40.0, &BODY, Color::WHITE);
        engine.release();
        assert_eq!(engine.cached_glyphs(), 0);
    }
}
