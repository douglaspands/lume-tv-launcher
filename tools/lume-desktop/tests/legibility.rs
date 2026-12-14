//! Legibility of the text over the undimmed wallpaper (wallpaper "Legibilidade sobre o papel de
//! parede", design-system "Sombra do texto sobre o papel de parede"), measured on frames of the
//! real OpenGL ES 2.0 backend: right outside the ink of every letter, the wallpaper darkened by the
//! text shadow gives at least 2.6:1 with the text color over the catalog's wallpapers, and 1.5:1
//! over a near-white picture (the author's choice of a soft shadow without a halo, 2026-12-13).
//!
//! The same scene is drawn twice: over a black picture, where the ink is what is bright (the shadow
//! is black on black), and over the background under test. The band 2 to 4 px outside the ink is
//! then read on the second one. Tests are skipped when no EGL implementation is available.

use lume_core::app::{Key, LumeApp};
use lume_core::home::config::{FrameClock, FrameClockPosition, FrameSettings};
use lume_core::theme::{vars, Color};
use lume_core::wallpaper::{custom, Image, WallpaperId};
use lume_desktop::demo::{self, Setup};
use lume_desktop::screenshot;
use std::sync::Arc;

const WIDTH: u32 = 1920;
const HEIGHT: u32 = 1080;
const SCALE: f32 = 1.5;

/// A logical (1280x720) area of the screen and the text color drawn in it.
struct Area {
    name: &'static str,
    rect: (f32, f32, f32, f32),
    color: Color,
}

#[derive(Clone, Copy)]
enum Background {
    Catalog(WallpaperId),
    Solid([u8; 3]),
}

#[derive(Clone, Copy, PartialEq)]
enum Scene {
    Home,
    Frame,
}

fn solid(rgb: [u8; 3]) -> Image {
    let mut pixels = Vec::with_capacity((WIDTH * HEIGHT * 3) as usize);
    for _ in 0..WIDTH * HEIGHT {
        pixels.extend_from_slice(&rgb);
    }
    Image {
        width: WIDTH,
        height: HEIGHT,
        rgb: pixels.into(),
    }
}

/// RGBA rows of `scene` over `background`, or `None` without EGL.
fn shoot(scene: Scene, background: Background) -> Option<Vec<u8>> {
    let frame = (scene == Scene::Frame).then_some(FrameSettings {
        clock: FrameClock::Fixed,
        position: FrameClockPosition::Center,
        date: true,
        ..FrameSettings::default()
    });
    let mut app: LumeApp = demo::app_with(&Setup {
        locale: Some("pt-BR".into()),
        favorites: Some(6),
        frame,
        ..Setup::default()
    });
    match background {
        Background::Catalog(id) => {
            custom::set_preview(None);
            app.config.wallpaper = id;
        }
        Background::Solid(rgb) => {
            custom::set_preview(Some(Arc::new(solid(rgb))));
            app.config.wallpaper = WallpaperId::Custom;
        }
    }
    let keys: &[Key] = &[];
    let result = match scene {
        Scene::Home => screenshot::render_app(WIDTH, HEIGHT, &mut app, keys, None),
        Scene::Frame => screenshot::render_app_then(
            WIDTH,
            HEIGHT,
            &mut app,
            keys,
            None,
            |app| app.force_frame(),
            &[],
        ),
    };
    match result {
        Ok(pixels) => Some(pixels),
        Err(e) if e.contains("EGL") || e.contains("GL context") => {
            eprintln!("skipped: {e}");
            None
        }
        Err(e) => panic!("{e}"),
    }
}

fn channel(c: f32) -> f32 {
    let c = c / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn luminance(rgb: [f32; 3]) -> f32 {
    0.2126 * channel(rgb[0]) + 0.7152 * channel(rgb[1]) + 0.0722 * channel(rgb[2])
}

fn contrast(a: f32, b: f32) -> f32 {
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

fn rgb_at(pixels: &[u8], x: i32, y: i32) -> [f32; 3] {
    let i = ((y as u32 * WIDTH + x as u32) * 4) as usize;
    [
        f32::from(pixels[i]),
        f32::from(pixels[i + 1]),
        f32::from(pixels[i + 2]),
    ]
}

/// The median luminance of the band 2 to 4 px outside the ink inside `area` (device px), with the
/// ink taken from `ink_shot` (the scene over black). `None` when the area has no ink.
fn band_luminance(ink_shot: &[u8], shot: &[u8], area: (i32, i32, i32, i32)) -> Option<f32> {
    let (x0, y0, x1, y1) = area;
    let (w, h) = (x1 - x0, y1 - y0);
    let ink: Vec<bool> = (y0..y1)
        .flat_map(|y| (x0..x1).map(move |x| (x, y)))
        .map(|(x, y)| luminance(rgb_at(ink_shot, x, y)) > 0.25)
        .collect();
    if !ink.iter().any(|&i| i) {
        return None;
    }
    // Distance (in px, chessboard) to the nearest ink, up to 5.
    let near = |x: i32, y: i32, r: i32| {
        (-r..=r).any(|dy| {
            (-r..=r).any(|dx| {
                let (nx, ny) = (x + dx, y + dy);
                nx >= 0 && ny >= 0 && nx < w && ny < h && ink[(ny * w + nx) as usize]
            })
        })
    };
    let mut band = Vec::new();
    for y in 0..h {
        for x in 0..w {
            if near(x, y, 4) && !near(x, y, 1) {
                band.push(luminance(rgb_at(shot, x0 + x, y0 + y)));
            }
        }
    }
    band.sort_by(f32::total_cmp);
    Some(band[band.len() / 2])
}

fn device(rect: (f32, f32, f32, f32)) -> (i32, i32, i32, i32) {
    let (x, y, w, h) = rect;
    (
        (x * SCALE) as i32,
        (y * SCALE) as i32,
        ((x + w) * SCALE) as i32,
        ((y + h) * SCALE) as i32,
    )
}

fn areas(scene: Scene) -> Vec<Area> {
    match scene {
        Scene::Home => vec![
            Area {
                name: "wordmark",
                rect: (112.0, 24.0, 88.0, 44.0),
                color: vars::TEXT,
            },
            Area {
                name: "active tab",
                rect: (228.0, 24.0, 72.0, 36.0),
                color: vars::TEXT,
            },
            Area {
                name: "inputs",
                rect: (1008.0, 24.0, 48.0, 44.0),
                color: vars::TEXT,
            },
            Area {
                name: "gear",
                rect: (1072.0, 24.0, 48.0, 44.0),
                color: vars::TEXT,
            },
            Area {
                name: "clock",
                rect: (1136.0, 24.0, 88.0, 44.0),
                color: vars::TEXT,
            },
            Area {
                name: "favorite name",
                rect: (240.0, 528.0, 800.0, 44.0),
                color: vars::TEXT,
            },
        ],
        Scene::Frame => vec![
            Area {
                name: "frame clock",
                rect: (440.0, 280.0, 400.0, 100.0),
                color: vars::TEXT,
            },
            Area {
                name: "frame date",
                rect: (440.0, 380.0, 400.0, 40.0),
                color: vars::TEXT,
            },
        ],
    }
}

/// The inactive tab (`--text-muted`), measured alone: whether it reaches 3:1 is the author's call
/// (see the change cinza-e-sombra-suave, task 3.5).
const INACTIVE_TAB: (f32, f32, f32, f32) = (316.0, 24.0, 76.0, 36.0);

fn text_rgb(color: Color) -> [f32; 3] {
    [f32::from(color.r), f32::from(color.g), f32::from(color.b)]
}

#[test]
fn the_text_over_every_wallpaper_reads_right_outside_its_ink() {
    // (name, background, the least contrast asked for)
    let backgrounds = [
        ("aurora", Background::Catalog(WallpaperId::Aurora), 2.6),
        (
            "mountain stars",
            Background::Catalog(WallpaperId::MountainStars),
            2.6,
        ),
        (
            "mirror lake",
            Background::Catalog(WallpaperId::MirrorLake),
            2.6,
        ),
        (
            "misty forest",
            Background::Catalog(WallpaperId::MistyForest),
            2.6,
        ),
        (
            "glass facade",
            Background::Catalog(WallpaperId::GlassFacade),
            2.6,
        ),
        (
            "synthwave grid",
            Background::Catalog(WallpaperId::SynthwaveGrid),
            2.6,
        ),
        ("near white", Background::Solid([244, 245, 247]), 1.5),
    ];
    let mut failures = Vec::new();
    for scene in [Scene::Home, Scene::Frame] {
        let Some(ink_shot) = shoot(scene, Background::Solid([0, 0, 0])) else {
            return;
        };
        for (background_name, background, least) in backgrounds {
            let Some(shot) = shoot(scene, background) else {
                return;
            };
            for area in areas(scene) {
                let band = band_luminance(&ink_shot, &shot, device(area.rect))
                    .unwrap_or_else(|| panic!("{}: no ink found", area.name));
                let ratio = contrast(luminance(text_rgb(area.color)), band);
                eprintln!("{background_name}: {}: {ratio:.2}:1", area.name);
                if ratio < least {
                    failures.push(format!("{background_name}: {}: {ratio:.2}:1", area.name));
                }
            }
            if scene == Scene::Home {
                if let Some(band) = band_luminance(&ink_shot, &shot, device(INACTIVE_TAB)) {
                    let ratio = contrast(luminance(text_rgb(vars::TEXT_MUTED)), band);
                    eprintln!("{background_name}: inactive tab: {ratio:.2}:1 (not asserted)");
                }
            }
        }
    }
    custom::set_preview(None);
    assert!(
        failures.is_empty(),
        "below the least contrast: {failures:#?}"
    );
}
