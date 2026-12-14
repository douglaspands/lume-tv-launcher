//! Command line of the desktop harness.

use lume_core::home::config::{FrameClock, FrameClockPosition};
use std::path::PathBuf;

#[derive(Debug, PartialEq, Eq)]
pub struct Options {
    /// Render this screen to a PNG file instead of opening a window.
    pub screenshot: Option<(String, PathBuf)>,
    pub width: u32,
    pub height: u32,
    /// BCP-47 language tag to use instead of the system language.
    pub locale: Option<String>,
    /// Stretch every text by 40% and add accents, to test truncation and font coverage.
    pub pseudo_locale: bool,
    /// Remote control keys to press, comma-separated, before taking the screenshot.
    pub keys: Option<String>,
    /// Show the clock in 12-hour format.
    pub clock_12h: bool,
    /// How many favorites to put in the dock (the first N demo apps) instead of the first-use setup.
    pub favorites: Option<usize>,
    /// Take the screenshot this many ms after the first splash frame (lume leaves and comes back
    /// after the keys), to see the splash and its reveal.
    pub splash: Option<u64>,
    /// The picture the `confirm` screen shows, as if the phone had sent it (PNG of 1920x1080).
    pub image: Option<PathBuf>,
    /// The picture frame clock, and its place when fixed.
    pub frame_clock: Option<(FrameClock, Option<FrameClockPosition>)>,
    /// The date under the picture frame clock.
    pub frame_date: bool,
    /// The idle time before the picture frame, in seconds (desktop only).
    pub frame_after_secs: Option<u64>,
    /// The wallpaper: a catalog id (`aurora`, `glass_facade`...) or a PNG shown as "Minha imagem".
    pub wallpaper: Option<String>,
}

impl Options {
    /// Whether any picture frame option was given (the picture frame is then on).
    pub fn frame_mode(&self) -> bool {
        self.frame_clock.is_some() || self.frame_date || self.frame_after_secs.is_some()
    }
}

/// `MODE[:POS]`: `hidden`, `fixed` or `cycle`, and `tl`, `tr`, `c`, `bl` or `br`.
fn parse_frame_clock(value: &str) -> Result<(FrameClock, Option<FrameClockPosition>), String> {
    let (mode, position) = match value.split_once(':') {
        Some((mode, position)) => (mode, Some(position)),
        None => (value, None),
    };
    let mode = FrameClock::from_str(mode)
        .ok_or_else(|| format!("invalid --frame-clock mode '{mode}' (hidden, fixed, cycle)"))?;
    let position = position
        .map(|p| {
            FrameClockPosition::from_str(p)
                .ok_or_else(|| format!("invalid --frame-clock position '{p}' (tl, tr, c, bl, br)"))
        })
        .transpose()?;
    Ok((mode, position))
}

pub const USAGE: &str = "\
usage: lume-desktop [--size WxH] [--locale TAG] [--pseudo-locale] [--keys LIST] [--favorites N] [--splash MS] [--image FILE.png] [--frame-clock MODE[:POS]] [--frame-date] [--frame-after-secs N] [--wallpaper ID|FILE.png] [--screenshot SCREEN FILE.png]

  --size WxH               surface size, e.g. 1280x720 (default) or 1920x1080
  --locale TAG             language to show, e.g. pt-BR or en
  --pseudo-locale          lengthen texts by 40% and accent them
  --keys LIST              press keys first, e.g. down,right,right,ok (up down left right ok back home menu)
  --clock-12h              show the clock in 12-hour format
  --favorites N            put the first N demo apps in the dock (0 to 12)
  --splash MS              come back to lume after the keys and shoot MS ms after the first splash
                           frame (no icons load here: the reveal starts at 600)
  --image FILE.png         the picture the confirm screen shows, 1920x1080 (default: a made-up photo)
  --frame-clock MODE[:POS] picture frame clock: hidden, fixed or cycle; POS tl, tr, c, bl or br
  --frame-date             show the date under the picture frame clock
  --frame-after-secs N     start the picture frame after N idle seconds (desktop only)
  --wallpaper ID|FILE.png  the wallpaper: aurora, mountain_stars, mirror_lake, misty_forest,
                           glass_facade, synthwave_grid, or a 1920x1080 PNG as Minha imagem
  --screenshot SCREEN FILE render SCREEN to a PNG file and exit (SCREEN frame: the picture frame)
";

pub fn parse(args: impl IntoIterator<Item = String>) -> Result<Options, String> {
    let mut options = Options {
        screenshot: None,
        width: 1280,
        height: 720,
        locale: None,
        pseudo_locale: false,
        keys: None,
        clock_12h: false,
        favorites: None,
        splash: None,
        image: None,
        frame_clock: None,
        frame_date: false,
        frame_after_secs: None,
        wallpaper: None,
    };
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        let mut value = |name: &str| args.next().ok_or_else(|| format!("{name} needs a value"));
        match arg.as_str() {
            "--size" => {
                let size = value("--size")?;
                let (w, h) = size
                    .split_once('x')
                    .ok_or_else(|| format!("invalid size '{size}', use WxH"))?;
                options.width = w
                    .parse()
                    .map_err(|_| format!("invalid width in '{size}'"))?;
                options.height = h
                    .parse()
                    .map_err(|_| format!("invalid height in '{size}'"))?;
                if options.width == 0 || options.height == 0 {
                    return Err(format!("invalid size '{size}'"));
                }
            }
            "--locale" => options.locale = Some(value("--locale")?),
            "--pseudo-locale" => options.pseudo_locale = true,
            "--keys" => options.keys = Some(value("--keys")?),
            "--clock-12h" => options.clock_12h = true,
            "--favorites" => {
                let n = value("--favorites")?;
                let count: usize = n
                    .parse()
                    .map_err(|_| format!("invalid number of favorites '{n}'"))?;
                if count > 12 {
                    return Err(format!("the dock holds at most 12 favorites, not {count}"));
                }
                options.favorites = Some(count);
            }
            "--splash" => {
                let ms = value("--splash")?;
                options.splash = Some(
                    ms.parse()
                        .map_err(|_| format!("invalid splash time '{ms}'"))?,
                );
            }
            "--image" => options.image = Some(PathBuf::from(value("--image")?)),
            "--frame-clock" => {
                options.frame_clock = Some(parse_frame_clock(&value("--frame-clock")?)?)
            }
            "--frame-date" => options.frame_date = true,
            "--wallpaper" => options.wallpaper = Some(value("--wallpaper")?),
            "--frame-after-secs" => {
                let secs = value("--frame-after-secs")?;
                options.frame_after_secs = Some(
                    secs.parse()
                        .ok()
                        .filter(|s| *s > 0)
                        .ok_or_else(|| format!("invalid --frame-after-secs '{secs}'"))?,
                );
            }
            "--screenshot" => {
                let screen = value("--screenshot")?;
                let file = value("--screenshot")?;
                options.screenshot = Some((screen, PathBuf::from(file)));
            }
            "-h" | "--help" => return Err(String::new()),
            other => return Err(format!("unknown argument '{other}'")),
        }
    }
    Ok(options)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_args(args: &[&str]) -> Result<Options, String> {
        parse(args.iter().map(|a| a.to_string()))
    }

    #[test]
    fn defaults() {
        let o = parse_args(&[]).unwrap();
        assert_eq!(
            (o.width, o.height, o.screenshot, o.locale, o.pseudo_locale),
            (1280, 720, None, None, false)
        );
    }

    #[test]
    fn all_options() {
        let o = parse_args(&[
            "--size",
            "1920x1080",
            "--locale",
            "pt-BR",
            "--pseudo-locale",
            "--screenshot",
            "home",
            "out.png",
        ])
        .unwrap();
        assert_eq!((o.width, o.height), (1920, 1080));
        assert_eq!(o.locale.as_deref(), Some("pt-BR"));
        assert!(o.pseudo_locale);
        assert_eq!(
            o.screenshot,
            Some(("home".to_string(), PathBuf::from("out.png")))
        );
    }

    #[test]
    fn frame_options() {
        let o = parse_args(&["--frame-clock", "fixed:bl", "--frame-date"]).unwrap();
        assert_eq!(
            o.frame_clock,
            Some((FrameClock::Fixed, Some(FrameClockPosition::BottomLeft)))
        );
        assert!(o.frame_date && o.frame_mode());
        assert_eq!(
            parse_args(&["--frame-clock", "cycle"]).unwrap().frame_clock,
            Some((FrameClock::Cycle, None))
        );
        assert_eq!(
            parse_args(&["--frame-after-secs", "5"])
                .unwrap()
                .frame_after_secs,
            Some(5)
        );
        assert!(!parse_args(&[]).unwrap().frame_mode());
        assert!(parse_args(&["--frame-clock", "spin"]).is_err());
        assert!(parse_args(&["--frame-clock", "fixed:middle"]).is_err());
        assert!(parse_args(&["--frame-after-secs", "0"]).is_err());
    }

    #[test]
    fn wallpaper_option() {
        assert_eq!(
            parse_args(&["--wallpaper", "glass_facade"])
                .unwrap()
                .wallpaper
                .as_deref(),
            Some("glass_facade")
        );
        assert_eq!(parse_args(&[]).unwrap().wallpaper, None);
        assert!(parse_args(&["--wallpaper"]).is_err());
    }

    #[test]
    fn favorites_option() {
        assert_eq!(
            parse_args(&["--favorites", "3"]).unwrap().favorites,
            Some(3)
        );
        assert_eq!(parse_args(&[]).unwrap().favorites, None);
    }

    #[test]
    fn bad_input_is_rejected() {
        assert!(parse_args(&["--size", "big"]).is_err());
        assert!(parse_args(&["--size", "0x720"]).is_err());
        assert!(parse_args(&["--locale"]).is_err());
        assert!(parse_args(&["--screenshot", "home"]).is_err());
        assert!(parse_args(&["--nope"]).is_err());
        assert!(parse_args(&["--favorites", "13"]).is_err());
        assert!(parse_args(&["--favorites", "many"]).is_err());
        assert!(parse_args(&["--splash", "soon"]).is_err());
        assert_eq!(parse_args(&["--splash", "725"]).unwrap().splash, Some(725));
    }
}
