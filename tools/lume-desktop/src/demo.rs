//! The demonstration data the harness runs with: apps of the design mockup and a fixed clock.

use lume_core::app::{Key, LumeApp};
use lume_core::app_icons::Art;
use lume_core::catalog::color::ICON_SIZE;
use lume_core::catalog::{Catalog, Discovered};
use lume_core::clock::WallClock;
use lume_core::home::config::HomeConfig;
use lume_core::i18n::Translator;
use lume_core::usage::UsageHistory;
use lume_core::wallpaper::WallpaperId;

/// 2026-10-19 21:45:00 UTC: the time shown in the design mockups.
pub const MOCKUP_TIME: u64 = 1_792_446_300;

/// A solid-color icon, so the catalog derives that color for apps lume does not know.
fn icon(rgb: u32) -> Vec<u32> {
    vec![0xFF00_0000 | rgb; ICON_SIZE * ICON_SIZE]
}

fn app(package: &str, label: &str, rgb: Option<u32>) -> Discovered {
    Discovered {
        package: package.to_string(),
        label: label.to_string(),
        activity: format!("{package}.Main"),
        leanback: true,
        system: false,
        icon: rgb.map(icon),
    }
}

/// The apps of the "Todos os apps" mockup (the known ones get their colors from the theme).
pub fn mockup_apps() -> Vec<Discovered> {
    vec![
        app("com.netflix.ninja", "Netflix", None),
        app("com.google.android.youtube.tv", "YouTube", None),
        app("com.amazon.amazonvideo.livingroom", "Prime Video", None),
        app("com.disney.disneyplus", "Disney+", None),
        app("com.wbd.stream", "Max", None),
        app("com.spotify.tv.android", "Spotify", None),
        app("com.globo.globotv", "Globoplay", None),
        app("com.android.vending", "Play Store", None),
        app("com.android.chrome", "Chrome", None),
        app("com.demo.games", "Jogos", Some(0x6B3FA5)),
        app("com.demo.gallery", "Galeria", Some(0xA3446E)),
        app("com.demo.music", "Música", Some(0xB3601A)),
        app("com.demo.cast", "Cast", Some(0x27757C)),
        app("com.demo.files", "Arquivos", Some(0x3E4A5C)),
    ]
}

pub struct Setup {
    pub locale: Option<String>,
    pub pseudo_locale: bool,
    pub is_24h: bool,
    /// The first N apps of [`mockup_apps`] as favorites, instead of the first-use ones.
    pub favorites: Option<usize>,
    /// The picture frame choices, in place of the first-use ones.
    pub frame: Option<lume_core::home::config::FrameSettings>,
    /// The idle time before the picture frame, in milliseconds (desktop only).
    pub frame_after_ms: Option<u64>,
    /// The wallpaper: a catalog id, or a PNG of 1920x1080 shown as "Minha imagem".
    pub wallpaper: Option<String>,
}

impl Default for Setup {
    fn default() -> Setup {
        Setup {
            locale: None,
            pseudo_locale: false,
            is_24h: true,
            favorites: None,
            frame: None,
            frame_after_ms: None,
            wallpaper: None,
        }
    }
}

/// Some shortcuts for the key mapping screen: settings with one or two keys, a key without a name
/// and apps, so the screen is seen with rows and keycaps of different widths.
pub fn map_some_keys(app: &mut LumeApp) {
    use lume_core::keys::{KeyTarget, SettingShortcut};
    let settings = [
        (SettingShortcut::Sleep, vec![183]),
        (SettingShortcut::Picture, vec![184, 165]),
        (SettingShortcut::Wifi, vec![999]),
    ];
    for (setting, codes) in settings {
        for code in codes {
            app.keys.add_code(&KeyTarget::Setting(setting), code);
        }
    }
    let packages: Vec<_> = app
        .catalog
        .apps()
        .iter()
        .take(2)
        .map(|a| a.package.clone())
        .collect();
    for (package, code) in packages.into_iter().zip([185, 186]) {
        app.keys.add_code(&KeyTarget::App(package), code);
    }
}

/// The computer's address on the local network, for the phone companion: the one a UDP socket
/// would leave from (connecting a UDP socket sends nothing). Named `eth0`, as a single wired
/// interface.
fn local_interfaces() -> Vec<(String, std::net::Ipv4Addr)> {
    // LUME_NO_NETWORK: as a TV without a network (the Receive image screen's message).
    if std::env::var_os("LUME_NO_NETWORK").is_some() {
        return Vec::new();
    }
    let socket = std::net::UdpSocket::bind(("0.0.0.0", 0));
    let address = socket.and_then(|s| {
        s.connect(("192.0.2.1", 9))?;
        s.local_addr()
    });
    match address {
        Ok(std::net::SocketAddr::V4(v4)) => vec![("eth0".to_string(), *v4.ip())],
        _ => Vec::new(),
    }
}

/// A made-up photo already framed by the phone (1920x1080): a dusk sky over hills, for the Confirm
/// screen.
pub fn sample_photo() -> lume_core::wallpaper::Image {
    let (width, height) = (1920u32, 1080u32);
    let mut rgb = Vec::with_capacity((width * height * 3) as usize);
    for y in 0..height {
        for x in 0..width {
            let t = y as f32 / height as f32;
            let hill = 760.0 + 80.0 * ((x as f32) / 170.0).sin() + 40.0 * ((x as f32) / 53.0).cos();
            let (r, g, b) = if (y as f32) > hill {
                (20.0 + 30.0 * t, 40.0 + 20.0 * t, 35.0)
            } else {
                (40.0 + 200.0 * t, 60.0 + 90.0 * t, 160.0 - 60.0 * t)
            };
            let sun = ((x as f32 - 1300.0).powi(2) + (y as f32 - 620.0).powi(2)).sqrt();
            let glow = (1.0 - sun / 220.0).max(0.0) * 140.0;
            rgb.extend_from_slice(&[
                (r + glow).min(255.0) as u8,
                (g + glow * 0.8).min(255.0) as u8,
                (b + glow * 0.4).min(255.0) as u8,
            ]);
        }
    }
    lume_core::wallpaper::Image {
        width,
        height,
        rgb: rgb.into(),
    }
}

/// A launcher with the mockup apps, as it looks on a first run.
pub fn app_with(setup: &Setup) -> LumeApp {
    let catalog = Catalog::from_discovered(&mockup_apps(), "app.lume.tv");
    let mut usage = UsageHistory::new();
    usage.mark_baseline(catalog.apps().iter().map(|a| a.package.as_str()));
    // Where "Minha imagem" keeps its source, as the app's files/ on the TV: LUME_DATA_DIR, or a
    // directory of this run under the system's temporary one (a fresh start every time).
    let files = std::env::var_os("LUME_DATA_DIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            std::env::temp_dir().join(format!("lume-desktop-{}", std::process::id()))
        });
    lume_core::wallpaper::custom::set_files_dir(files);
    lume_core::companion::set_interface_provider(local_interfaces);
    let mut config = HomeConfig::first_use(&catalog);
    if let Some(count) = setup.favorites {
        config.favorites = mockup_apps()
            .into_iter()
            .take(count)
            .map(|app| app.package)
            .collect();
    }
    let preferred: Vec<&str> = setup.locale.as_deref().into_iter().collect();
    let mut translator = Translator::new(&preferred);
    if setup.pseudo_locale {
        translator = translator.pseudo();
    }
    let clock = WallClock {
        unix_secs: MOCKUP_TIME,
        utc_offset_secs: 0,
        is_24h: setup.is_24h,
    };
    if let Some(frame) = setup.frame {
        config.frame = frame;
    }
    if let Some(choice) = &setup.wallpaper {
        config.wallpaper = wallpaper_of(choice).unwrap_or_else(|e| {
            eprintln!("error: {e}");
            std::process::exit(2)
        });
    }
    let mut app = LumeApp::new(catalog, usage, config, translator, clock);
    app.inputs_available = true;
    app.set_frame_after_ms(setup.frame_after_ms);
    app
}

/// The wallpaper `choice` names: a catalog id, or a PNG file of 1920x1080 that becomes "Minha
/// imagem" (shown as the Confirm screen's picture is, without applying it).
fn wallpaper_of(choice: &str) -> Result<WallpaperId, String> {
    if let Some(id) = WallpaperId::from_str(choice).filter(|id| *id != WallpaperId::Custom) {
        return Ok(id);
    }
    let path = std::path::Path::new(choice);
    if path
        .extension()
        .is_none_or(|e| !e.eq_ignore_ascii_case("png"))
    {
        let ids: Vec<&str> = WallpaperId::ALL.iter().map(|id| id.as_str()).collect();
        return Err(format!(
            "unknown wallpaper '{choice}' (use {} or a .png file)",
            ids.join(", ")
        ));
    }
    let (width, height, rgb) = crate::png_out::read_rgb(path)?;
    if (width, height) != (1920, 1080) {
        return Err(format!(
            "--wallpaper {choice}: the picture must be 1920x1080"
        ));
    }
    let image = lume_core::wallpaper::Image {
        width,
        height,
        rgb: rgb.into(),
    };
    lume_core::wallpaper::custom::set_preview(Some(std::sync::Arc::new(image)));
    Ok(WallpaperId::Custom)
}

/// A made-up TV's information sheet, with a few lines left out as a real system sometimes does.
fn demo_device_info() -> lume_core::device_info::DeviceInfo {
    use lume_core::device_info::{DeviceInfo, Field, Link, Value};
    let mut info = DeviceInfo::default();
    for (field, text) in [
        (Field::Brand, "TCL"),
        (Field::Model, "55C715"),
        (Field::Manufacturer, "TCL"),
        (Field::Board, "t962x3"),
        (Field::Soc, "Amlogic T962X3"),
        (Field::Cpu, "Cortex-A55"),
        (Field::Abi, "arm64-v8a"),
        (Field::Gpu, "Mali-G31"),
        (Field::OpenGl, "OpenGL ES 3.2"),
        (Field::Android, "11"),
        (Field::Api, "30"),
        (Field::Firmware, "RTVA.211202.0204 release-keys"),
        (Field::Kernel, "4.9.269"),
        (Field::Resolution, "1920 × 1080"),
        (Field::Ip, "192.168.0.24"),
    ] {
        info.set_text(field, text);
    }
    info.set(Field::Cores, Value::Count(4));
    info.set(Field::Ram, Value::Bytes(2_000_000_000));
    info.set(Field::MemoryProfile, Value::LowRam(false));
    info.set(Field::StorageTotal, Value::Bytes(12_000_000_000));
    info.set(Field::StorageFree, Value::Bytes(7_300_000_000));
    info.set(Field::RefreshRate, Value::Hertz(60.0));
    info.set(Field::Density, Value::Dpi(213));
    info.set(Field::Connection, Value::Link(Link::WiFi));
    info
}

/// Feeds the settings panel the numbers of a made-up TV, as the platform would every 2 seconds,
/// and the TV information screen its sheet when it opens.
pub fn feed_stats(app: &mut LumeApp, now_ms: u64) {
    use lume_core::stats::{CpuReading, Stats};
    if app.wants_device_info() {
        app.apply_device_info(demo_device_info());
    }
    if app.stats_deadline(now_ms).is_some_and(|at| at <= now_ms) {
        app.apply_stats(
            Stats {
                memory_total_kb: 2_000_000,
                memory_available_kb: 820_000,
                disk_total: 12_000_000_000,
                disk_free: 7_300_000_000,
                cpu: CpuReading::Freq {
                    current: 1_350_000,
                    max: 1_500_000,
                },
            },
            now_ms,
        );
    }
}

/// The color of every synthetic banner: a light yellow no app here has, so a ring of the tile
/// color around it shows in a capture.
pub const SYNTHETIC_BANNER: u32 = 0xF0D060;

/// Stand-ins for the pictures the platform fetches, which the desktop cannot read: a solid banner
/// for every app tile and an opaque white icon for every favorite. Reserves their cells and
/// returns each region (`[x, y, width, height]`) with its premultiplied RGBA pixels.
pub fn synthetic_icons(app: &mut LumeApp) -> Vec<([u32; 4], Vec<u8>)> {
    let solid = |region: [u32; 4], rgb: u32| {
        let pixel = [(rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8, 0xFF];
        (region, pixel.repeat((region[2] * region[3]) as usize))
    };
    let packages: Vec<String> = app
        .catalog
        .apps()
        .iter()
        .map(|a| a.package.clone())
        .collect();
    let mut uploads = Vec::new();
    for package in &packages {
        if let Some(region) = app.icons.reserve(package, Art::Banner) {
            uploads.push(solid(region, SYNTHETIC_BANNER));
        }
    }
    for package in app.config.favorites.clone() {
        if let Some(region) = app.icons.reserve_dock(&package) {
            uploads.push(solid(region, 0xFFFFFF));
        }
    }
    uploads
}

/// Parses names such as `down`, `right` and `ok`.
pub fn parse_keys(text: &str) -> Result<Vec<Key>, String> {
    text.split(',')
        .filter(|name| !name.trim().is_empty())
        .map(|name| {
            Key::parse_name(name).ok_or_else(|| {
                format!(
                    "unknown key '{}' (use up, down, left, right, ok, back, home, menu)",
                    name.trim()
                )
            })
        })
        .collect()
}
