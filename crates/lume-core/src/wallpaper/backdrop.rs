//! How bright the wallpaper is behind each text drawn over it, so the text shadow can follow it:
//! invisible over the dark wallpapers, stronger only where the picture is bright (design-system
//! "Sombra do texto sobre o papel de parede").
//!
//! The brightness comes from the wallpaper's 128x72 thumbnail (one texel per 10x10 logical px),
//! read once per wallpaper: the catalog's from the thumbnail atlas, "Minha imagem" from its own.

use super::{custom, decompress_thumbnails, Image, WallpaperId, THUMBNAILS_WIDTH};
use crate::render::Rect;

const W: usize = custom::THUMB_WIDTH as usize;
const H: usize = custom::THUMB_HEIGHT as usize;
/// The logical screen the thumbnail covers.
const SCREEN_W: f32 = 1280.0;
const SCREEN_H: f32 = 720.0;

/// Relative luminance under which the shadow is not drawn at all: the author wants it seen only
/// over bright pictures (white text keeps about 3:1 over this without help).
pub const SHADOW_FROM: f32 = 0.25;
/// Relative luminance from which the shadow is drawn at full strength (the tokens' values).
pub const SHADOW_FULL: f32 = 0.7;

/// The luminance of a wallpaper, coarse (128x72), and which picture it was read from.
#[derive(Clone, Debug, PartialEq)]
pub struct Backdrop {
    key: (WallpaperId, u64),
    /// Relative luminance per thumbnail texel, 0..255 for 0.0..1.0; empty when unknown.
    luminance: Vec<u8>,
}

impl Backdrop {
    /// What `id` shows now ("Minha imagem" changes with [`custom::generation`]).
    pub fn key_of(id: WallpaperId) -> (WallpaperId, u64) {
        match id {
            WallpaperId::Custom => (id, custom::generation()),
            _ => (id, 0),
        }
    }

    /// Reads the brightness of `id`'s picture.
    pub fn of(id: WallpaperId) -> Backdrop {
        let key = Backdrop::key_of(id);
        let luminance = match id {
            WallpaperId::Custom => custom_thumbnail()
                .map(|thumb| luminance_of(&thumb.rgb, 3, 0, 0, W))
                .unwrap_or_default(),
            catalog => {
                let atlas = decompress_thumbnails();
                let uv = catalog.thumb_uv();
                let x0 = (uv.x * THUMBNAILS_WIDTH as f32).round() as usize;
                let y0 = (uv.y * super::THUMBNAILS_HEIGHT as f32).round() as usize;
                luminance_of(&atlas, 4, x0, y0, THUMBNAILS_WIDTH as usize)
            }
        };
        Backdrop { key, luminance }
    }

    /// The same brightness everywhere (tests and previews), for what `id` shows now.
    #[doc(hidden)]
    pub fn uniform(id: WallpaperId, luminance: f32) -> Backdrop {
        Backdrop {
            key: Backdrop::key_of(id),
            luminance: vec![(luminance.clamp(0.0, 1.0) * 255.0).round() as u8; W * H],
        }
    }

    /// Whether this was read from what `id` shows now.
    pub fn is_for(&self, id: WallpaperId) -> bool {
        self.key == Backdrop::key_of(id)
    }

    /// The brightest relative luminance (0.0 to 1.0) behind `rect` (logical px) and a little
    /// around it, where the halo falls; 1.0 when the picture is unknown.
    pub fn brightest(&self, rect: Rect) -> f32 {
        if self.luminance.len() != W * H {
            return 1.0;
        }
        let around = rect.grow(8.0);
        let col = |x: f32| ((x / SCREEN_W * W as f32).floor().max(0.0) as usize).min(W - 1);
        let row = |y: f32| ((y / SCREEN_H * H as f32).floor().max(0.0) as usize).min(H - 1);
        let (x0, x1) = (col(around.x), col(around.right()));
        let (y0, y1) = (row(around.y), row(around.bottom()));
        let mut brightest = 0u8;
        for y in y0..=y1 {
            for x in x0..=x1 {
                brightest = brightest.max(self.luminance[y * W + x]);
            }
        }
        f32::from(brightest) / 255.0
    }

    /// How much of the text shadow a text in `rect` takes (0.0 to 1.0): none over a dark
    /// background, rising smoothly to the full shadow over a bright one.
    pub fn shadow_strength(&self, rect: Rect) -> f32 {
        let t =
            ((self.brightest(rect) - SHADOW_FROM) / (SHADOW_FULL - SHADOW_FROM)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }
}

/// "Minha imagem"'s 128x72 thumbnail: the editor's, or one made from the picture on the Confirm
/// screen.
fn custom_thumbnail() -> Option<std::sync::Arc<Image>> {
    if let Some(preview) = custom::preview() {
        return Some(std::sync::Arc::new(custom::thumbnail_of(&preview)));
    }
    custom::thumbnail().map(|(_, thumb)| thumb)
}

/// The relative luminance of a 128x72 block at (`x0`, `y0`) of an image `stride` px wide with
/// `channels` bytes per px.
fn luminance_of(pixels: &[u8], channels: usize, x0: usize, y0: usize, stride: usize) -> Vec<u8> {
    let linear = |c: u8| {
        let c = f32::from(c) / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    let mut out = Vec::with_capacity(W * H);
    for y in 0..H {
        for x in 0..W {
            let i = ((y0 + y) * stride + x0 + x) * channels;
            let Some(px) = pixels.get(i..i + 3) else {
                out.push(255);
                continue;
            };
            let l = 0.2126 * linear(px[0]) + 0.7152 * linear(px[1]) + 0.0722 * linear(px[2]);
            out.push((l * 255.0).round() as u8);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dark_wallpapers_get_no_shadow_behind_the_top_bar() {
        let bar = Rect::new(96.0, 24.0, 1128.0, 44.0);
        for id in WallpaperId::ALL {
            let b = Backdrop::of(id);
            eprintln!(
                "{}: brightest {:.2}, shadow {:.2}",
                id.as_str(),
                b.brightest(bar),
                b.shadow_strength(bar)
            );
        }
        assert_eq!(Backdrop::of(WallpaperId::Aurora).shadow_strength(bar), 0.0);
    }

    #[test]
    fn the_strength_rises_smoothly_with_the_brightness() {
        let mut b = Backdrop {
            key: (WallpaperId::Custom, 0),
            luminance: vec![0; W * H],
        };
        let rect = Rect::new(100.0, 100.0, 50.0, 20.0);
        assert_eq!(b.shadow_strength(rect), 0.0);
        let mut previous = 0.0;
        for level in [40u8, 80, 120, 160, 200, 255] {
            b.luminance.iter_mut().for_each(|l| *l = level);
            let s = b.shadow_strength(rect);
            assert!(s >= previous, "{level}: {s} < {previous}");
            previous = s;
        }
        assert_eq!(previous, 1.0);
        // Unknown picture: the full shadow, to be safe.
        b.luminance.clear();
        assert_eq!(b.shadow_strength(rect), 1.0);
    }
}
