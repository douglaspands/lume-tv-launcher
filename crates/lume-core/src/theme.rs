//! The compiled-in theme.
//!
//! `build.rs` parses `themes/lume/theme.css` with `lume-css` and generates
//! [`THEME`] and the [`vars`] constants, so no parsing happens at runtime.

/// No text is rendered smaller than this many logical units.
pub const MIN_FONT_SIZE: f32 = 16.0;

/// The type scale (same as `lume_css::FONT_SCALE`): text is rendered only in these sizes.
pub const FONT_SCALE: [f32; 6] = [16.0, 18.0, 20.0, 22.0, 28.0, 40.0];

/// The display level (`--font-display`, same as `lume_css::DISPLAY_FONT_SIZE`): only the time of the
/// picture frame clock uses it; the build warns about any other component.
pub const DISPLAY_FONT_SIZE: f32 = 64.0;

/// The size of the scale nearest to `size` (the larger one on a tie); the build already warns
/// about sizes outside the scale.
pub fn nearest_font_size(size: f32) -> f32 {
    if size == DISPLAY_FONT_SIZE {
        return size;
    }
    FONT_SCALE
        .into_iter()
        .min_by(|a, b| {
            (a - size)
                .abs()
                .total_cmp(&(b - size).abs())
                .then(b.total_cmp(a))
        })
        .unwrap_or(MIN_FONT_SIZE)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub const WHITE: Color = Color {
        r: 255,
        g: 255,
        b: 255,
        a: 255,
    };
    pub const TRANSPARENT: Color = Color {
        r: 0,
        g: 0,
        b: 0,
        a: 0,
    };

    pub const fn rgb(r: u8, g: u8, b: u8) -> Color {
        Color { r, g, b, a: 255 }
    }

    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color {
        Color { r, g, b, a }
    }

    /// Straight (non-premultiplied) RGBA as floats from 0.0 to 1.0.
    pub fn to_f32(self) -> [f32; 4] {
        [self.r, self.g, self.b, self.a].map(|c| f32::from(c) / 255.0)
    }
}

/// Support gray (`#5F6368`): focused fill on light cards for the light accents (`White`, `Gray`),
/// which would vanish on `--menu-surface`; paired with light text (`#F1F4F9`, 5.5:1).
pub const SUPPORT_GRAY: Color = Color::rgb(0x5F, 0x63, 0x68);

/// Curated accent color presets for `--primary` and the matching Splash screen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AccentColor {
    #[default]
    Blue,
    Aurora,
    Emerald,
    Amber,
    Coral,
    Rose,
    Violet,
    Red,
    White,
    Gray,
    Black,
}

/// Resolved runtime colors derived from an [`AccentColor`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AccentPalette {
    pub primary: Color,
    pub on_primary: Color,
    /// T7 dark surface used as the Splash screen background.
    pub splash_bg: Color,
    /// Focused fill on light cards (`.menu-item:focus`, `.menu-button:focus`, etc.).
    pub menu_focus_bg: Color,
    /// Focused text color on light cards.
    pub menu_focus_fg: Color,
    /// Optional subtle outer ring for dark-on-dark focus legibility (`Black` only).
    pub contrast_ring: Option<Color>,
    /// CSS hex representation of `primary` (for the companion web page).
    pub primary_hex: &'static str,
}

impl AccentColor {
    /// All curated accent presets in display order.
    pub const ALL: [AccentColor; 11] = [
        AccentColor::Blue,
        AccentColor::Aurora,
        AccentColor::Emerald,
        AccentColor::Amber,
        AccentColor::Coral,
        AccentColor::Rose,
        AccentColor::Violet,
        AccentColor::Red,
        AccentColor::White,
        AccentColor::Gray,
        AccentColor::Black,
    ];

    pub const fn as_str(&self) -> &'static str {
        match self {
            AccentColor::Blue => "blue",
            AccentColor::Aurora => "aurora",
            AccentColor::Emerald => "emerald",
            AccentColor::Amber => "amber",
            AccentColor::Coral => "coral",
            AccentColor::Rose => "rose",
            AccentColor::Violet => "violet",
            AccentColor::Red => "red",
            AccentColor::White => "white",
            AccentColor::Gray => "gray",
            AccentColor::Black => "black",
        }
    }

    #[allow(clippy::should_implement_trait)]
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "blue" => Some(AccentColor::Blue),
            "aurora" => Some(AccentColor::Aurora),
            "emerald" => Some(AccentColor::Emerald),
            "amber" => Some(AccentColor::Amber),
            "coral" => Some(AccentColor::Coral),
            "rose" => Some(AccentColor::Rose),
            "violet" => Some(AccentColor::Violet),
            "red" => Some(AccentColor::Red),
            "white" => Some(AccentColor::White),
            "gray" => Some(AccentColor::Gray),
            "black" => Some(AccentColor::Black),
            _ => None,
        }
    }

    pub const fn palette(self) -> AccentPalette {
        const DARK_ON_PRIMARY: Color = Color::rgb(0x0C, 0x17, 0x1F);
        const LIGHT_ON_PRIMARY: Color = Color::rgb(0xF1, 0xF4, 0xF9);

        let (primary, on_primary, splash_bg, primary_hex) = match self {
            AccentColor::Blue => (
                Color::rgb(0x4D, 0xB3, 0xFF),
                DARK_ON_PRIMARY,
                Color::rgb(0x0C, 0x17, 0x1F),
                "#4DB3FF",
            ),
            AccentColor::Aurora => (
                Color::rgb(0x00, 0xC0, 0xB2),
                DARK_ON_PRIMARY,
                Color::rgb(0x07, 0x1B, 0x1A),
                "#00C0B2",
            ),
            AccentColor::Emerald => (
                Color::rgb(0x57, 0xC0, 0x71),
                DARK_ON_PRIMARY,
                Color::rgb(0x09, 0x1A, 0x10),
                "#57C071",
            ),
            AccentColor::Amber => (
                Color::rgb(0xEC, 0x9A, 0x00),
                DARK_ON_PRIMARY,
                Color::rgb(0x1C, 0x14, 0x06),
                "#EC9A00",
            ),
            AccentColor::Coral => (
                Color::rgb(0xFF, 0x81, 0x63),
                DARK_ON_PRIMARY,
                Color::rgb(0x1E, 0x10, 0x0C),
                "#FF8163",
            ),
            AccentColor::Rose => (
                Color::rgb(0xFA, 0x7A, 0xBC),
                DARK_ON_PRIMARY,
                Color::rgb(0x1D, 0x0E, 0x17),
                "#FA7ABC",
            ),
            AccentColor::Violet => (
                Color::rgb(0xAC, 0x96, 0xFF),
                DARK_ON_PRIMARY,
                Color::rgb(0x13, 0x0F, 0x21),
                "#AC96FF",
            ),
            AccentColor::Red => (
                Color::rgb(0xFF, 0x54, 0x49),
                DARK_ON_PRIMARY,
                Color::rgb(0x1F, 0x0B, 0x0A),
                "#FF5449",
            ),
            AccentColor::White => (
                Color::rgb(0xF1, 0xF4, 0xF9),
                DARK_ON_PRIMARY,
                Color::rgb(0x14, 0x16, 0x19),
                "#F1F4F9",
            ),
            AccentColor::Gray => (
                Color::rgb(0x9A, 0xA0, 0xA6),
                DARK_ON_PRIMARY,
                Color::rgb(0x12, 0x14, 0x16),
                "#9AA0A6",
            ),
            AccentColor::Black => (
                Color::rgb(0x11, 0x15, 0x1A),
                LIGHT_ON_PRIMARY,
                Color::rgb(0x07, 0x09, 0x0C),
                "#11151A",
            ),
        };

        let (menu_focus_bg, menu_focus_fg) = match self {
            AccentColor::White | AccentColor::Gray => (SUPPORT_GRAY, LIGHT_ON_PRIMARY),
            _ => (primary, on_primary),
        };

        let contrast_ring = match self {
            AccentColor::Black => Some(Color::rgba(255, 255, 255, 115)),
            _ => None,
        };

        AccentPalette {
            primary,
            on_primary,
            splash_bg,
            menu_focus_bg,
            menu_focus_fg,
            contrast_ring,
            primary_hex,
        }
    }

    pub const fn title_string_id(self) -> crate::i18n::StringId {
        use crate::i18n::StringId;
        match self {
            AccentColor::Blue => StringId::AccentBlue,
            AccentColor::Aurora => StringId::AccentAurora,
            AccentColor::Emerald => StringId::AccentEmerald,
            AccentColor::Amber => StringId::AccentAmber,
            AccentColor::Coral => StringId::AccentCoral,
            AccentColor::Rose => StringId::AccentRose,
            AccentColor::Violet => StringId::AccentViolet,
            AccentColor::Red => StringId::AccentRed,
            AccentColor::White => StringId::AccentWhite,
            AccentColor::Gray => StringId::AccentGray,
            AccentColor::Black => StringId::AccentBlack,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GradientStop {
    pub color: Color,
    /// Position from 0.0 to 1.0 along the gradient line.
    pub position: f32,
}

/// The most color stops a gradient has (the rectangle shader takes three).
pub const MAX_GRADIENT_STOPS: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gradient {
    /// CSS angle: 0 = up, 90 = right, 180 = down.
    pub angle_deg: f32,
    /// The stops; only the first `len` are used.
    pub stops: [GradientStop; MAX_GRADIENT_STOPS],
    pub len: usize,
}

impl Gradient {
    /// A gradient of 2 or 3 stops.
    pub const fn new(angle_deg: f32, stops: &[GradientStop]) -> Gradient {
        assert!(
            stops.len() >= 2 && stops.len() <= MAX_GRADIENT_STOPS,
            "a gradient has 2 or 3 stops"
        );
        let mut padded = [stops[0]; MAX_GRADIENT_STOPS];
        let mut i = 0;
        while i < stops.len() {
            padded[i] = stops[i];
            i += 1;
        }
        Gradient {
            angle_deg,
            stops: padded,
            len: stops.len(),
        }
    }

    pub fn stops(&self) -> &[GradientStop] {
        &self.stops[..self.len]
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Paint {
    Solid(Color),
    Gradient(Gradient),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Outline {
    pub width: f32,
    pub color: Color,
}

impl Outline {
    pub const NONE: Outline = Outline {
        width: 0.0,
        color: Color::TRANSPARENT,
    };
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shadow {
    pub offset_x: f32,
    pub offset_y: f32,
    pub blur: f32,
    pub spread: f32,
    pub color: Color,
}

impl Shadow {
    pub const NONE: Shadow = Shadow {
        offset_x: 0.0,
        offset_y: 0.0,
        blur: 0.0,
        spread: 0.0,
        color: Color::TRANSPARENT,
    };
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Curve {
    Linear,
    Ease,
    EaseIn,
    EaseOut,
    EaseInOut,
    CubicBezier(f32, f32, f32, f32),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transition {
    pub duration_ms: f32,
    pub curve: Curve,
}

/// The properties one rule sets. `None` means "not set by this rule".
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Style {
    pub background: Option<Paint>,
    pub color: Option<Color>,
    pub opacity: Option<f32>,
    pub border_radius: Option<f32>,
    pub outline: Option<Outline>,
    pub outline_offset: Option<f32>,
    pub box_shadow: Option<Shadow>,
    pub font_size: Option<f32>,
    pub font_weight: Option<u16>,
    pub letter_spacing: Option<f32>,
    pub line_height: Option<f32>,
    /// Top, right, bottom, left.
    pub padding: Option<[f32; 4]>,
    pub gap: Option<f32>,
    pub width: Option<f32>,
    pub height: Option<f32>,
    pub scale: Option<f32>,
    pub transition: Option<Transition>,
}

impl Style {
    pub const EMPTY: Style = Style {
        background: None,
        color: None,
        opacity: None,
        border_radius: None,
        outline: None,
        outline_offset: None,
        box_shadow: None,
        font_size: None,
        font_weight: None,
        letter_spacing: None,
        line_height: None,
        padding: None,
        gap: None,
        width: None,
        height: None,
        scale: None,
        transition: None,
    };
}

/// A fully resolved style: every property has a value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ComputedStyle {
    pub background: Option<Paint>,
    pub color: Color,
    pub opacity: f32,
    pub border_radius: f32,
    /// `None` when there is no visible outline.
    pub outline: Option<Outline>,
    pub outline_offset: f32,
    /// `None` when there is no visible shadow.
    pub box_shadow: Option<Shadow>,
    pub font_size: f32,
    pub font_weight: u16,
    pub letter_spacing: f32,
    /// Distance between the baselines of two lines of text; 0 is the font's own line spacing.
    pub line_height: f32,
    pub padding: [f32; 4],
    pub gap: f32,
    pub width: Option<f32>,
    pub height: Option<f32>,
    pub scale: f32,
    pub transition: Option<Transition>,
}

impl ComputedStyle {
    pub const DEFAULT: ComputedStyle = ComputedStyle {
        background: None,
        color: Color::WHITE,
        opacity: 1.0,
        border_radius: 0.0,
        outline: None,
        outline_offset: 0.0,
        box_shadow: None,
        font_size: 20.0,
        font_weight: 500,
        letter_spacing: 0.0,
        line_height: 0.0,
        padding: [0.0; 4],
        gap: 0.0,
        width: None,
        height: None,
        scale: 1.0,
        transition: None,
    };

    /// Applies the properties `style` sets on top of `self`.
    pub fn overlay(mut self, style: &Style) -> ComputedStyle {
        if let Some(v) = style.background {
            self.background = Some(v);
        }
        if let Some(v) = style.color {
            self.color = v;
        }
        if let Some(v) = style.opacity {
            self.opacity = v;
        }
        if let Some(v) = style.border_radius {
            self.border_radius = v;
        }
        if let Some(v) = style.outline {
            self.outline = (v.width > 0.0 && v.color.a > 0).then_some(v);
        }
        if let Some(v) = style.outline_offset {
            self.outline_offset = v;
        }
        if let Some(v) = style.box_shadow {
            self.box_shadow = (v.color.a > 0).then_some(v);
        }
        if let Some(v) = style.font_size {
            // Smaller text is unreadable on a TV, and sizes off the scale blur at 1.5x.
            self.font_size = nearest_font_size(v);
        }
        if let Some(v) = style.font_weight {
            self.font_weight = v;
        }
        if let Some(v) = style.letter_spacing {
            self.letter_spacing = v;
        }
        if let Some(v) = style.line_height {
            self.line_height = v;
        }
        if let Some(v) = style.padding {
            self.padding = v;
        }
        if let Some(v) = style.gap {
            self.gap = v;
        }
        if let Some(v) = style.width {
            self.width = Some(v);
        }
        if let Some(v) = style.height {
            self.height = Some(v);
        }
        if let Some(v) = style.scale {
            self.scale = v;
        }
        if let Some(v) = style.transition {
            self.transition = Some(v);
        }
        self
    }
}

/// Which pseudo-classes currently apply to an element.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StateFlags {
    pub focus: bool,
    pub active: bool,
    pub disabled: bool,
}

impl StateFlags {
    pub const NONE: StateFlags = StateFlags {
        focus: false,
        active: false,
        disabled: false,
    };
    pub const FOCUS: StateFlags = StateFlags {
        focus: true,
        active: false,
        disabled: false,
    };
    pub const ACTIVE: StateFlags = StateFlags {
        focus: false,
        active: true,
        disabled: false,
    };
    pub const DISABLED: StateFlags = StateFlags {
        focus: false,
        active: false,
        disabled: true,
    };
}

/// The rules of one component, one [`Style`] per pseudo-class.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ComponentTheme {
    pub base: Style,
    pub focus: Style,
    pub active: Style,
    pub disabled: Style,
}

impl ComponentTheme {
    /// Resolves the style for `state` on top of `parent`.
    /// Precedence, lowest first: base, active, focus, disabled.
    pub fn resolve_over(&self, parent: ComputedStyle, state: StateFlags) -> ComputedStyle {
        let mut style = parent.overlay(&self.base);
        if state.active {
            style = style.overlay(&self.active);
        }
        if state.focus {
            style = style.overlay(&self.focus);
        }
        if state.disabled {
            style = style.overlay(&self.disabled);
        }
        style
    }
}

include!(concat!(env!("OUT_DIR"), "/theme_generated.rs"));

impl Theme {
    /// Returns a copy of `self` with every accent-dependent component updated for `accent`.
    /// Pure value copy with zero heap allocations.
    pub fn with_accent(&self, accent: AccentColor) -> Theme {
        fn set_outline_color(style: &mut Style, color: Color) {
            if let Some(outline) = &mut style.outline {
                outline.color = color;
            }
        }

        let palette = accent.palette();
        let mut theme = *self;

        set_outline_color(&mut theme.icon_button.focus, palette.primary);

        theme.button.focus.background = Some(Paint::Solid(palette.primary));
        theme.button.focus.color = Some(palette.on_primary);
        set_outline_color(&mut theme.button.focus, palette.primary);

        set_outline_color(&mut theme.button_secondary.focus, palette.primary);
        set_outline_color(&mut theme.button_danger.focus, palette.primary);
        set_outline_color(&mut theme.tile.focus, palette.primary);

        theme.settings_item.focus.background = Some(Paint::Solid(palette.primary));
        theme.settings_item.focus.color = Some(palette.on_primary);
        set_outline_color(&mut theme.settings_item.focus, palette.primary);

        set_outline_color(&mut theme.editor_row.focus, palette.primary);

        theme.chip.active.background = Some(Paint::Solid(palette.primary));
        theme.chip.active.color = Some(palette.on_primary);
        set_outline_color(&mut theme.chip.focus, palette.primary);

        // Light-card components use `menu_focus_bg` / `menu_focus_fg` so `White` keeps contrast.
        theme.menu_item.focus.background = Some(Paint::Solid(palette.menu_focus_bg));
        theme.menu_item.focus.color = Some(palette.menu_focus_fg);
        theme.menu_button.focus.background = Some(Paint::Solid(palette.menu_focus_bg));
        theme.menu_button.focus.color = Some(palette.menu_focus_fg);
        theme.menu_button_danger.focus.background = Some(Paint::Solid(palette.menu_focus_bg));
        theme.menu_button_danger.focus.color = Some(palette.menu_focus_fg);

        theme
    }

    /// Returns the default compiled-in theme adapted to `accent`.
    pub fn for_accent(accent: AccentColor) -> Theme {
        THEME.with_accent(accent)
    }

    /// Resolves a component's style. Text properties not set by the component
    /// are inherited from `.app`.
    pub fn resolve(&self, component: &ComponentTheme, state: StateFlags) -> ComputedStyle {
        let root = self
            .app
            .resolve_over(ComputedStyle::DEFAULT, StateFlags::NONE);
        // Only text properties are inherited; boxes are not.
        let inherited = ComputedStyle {
            color: root.color,
            font_size: root.font_size,
            font_weight: root.font_weight,
            letter_spacing: root.letter_spacing,
            line_height: root.line_height,
            ..ComputedStyle::DEFAULT
        };
        component.resolve_over(inherited, state)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tile_is_resolved_with_inherited_text_defaults() {
        let tile = THEME.resolve(&THEME.tile, StateFlags::NONE);
        assert_eq!(tile.width, Some(172.0));
        assert_eq!(tile.height, Some(97.0));
        assert_eq!(tile.border_radius, 12.0);
        assert_eq!(tile.font_size, 22.0);
        assert_eq!(tile.scale, 1.0);
        assert!(tile.outline.is_none());
    }

    #[test]
    fn focus_overlays_the_base_style() {
        let focused = THEME.resolve(&THEME.tile, StateFlags::FOCUS);
        assert_eq!(focused.scale, 1.05);
        let ring = focused.outline.expect("focus ring");
        assert_eq!(ring.width, 4.0);
        assert_eq!(ring.color, vars::PRIMARY);
        // The ring and the scale tell the focus; the tile does not float, so it has no shadow.
        assert!(focused.box_shadow.is_none());
        // Properties the focus rule does not set come from the base rule.
        assert_eq!(focused.border_radius, 12.0);
    }

    #[test]
    fn active_tab_is_bold_and_bright() {
        let inactive = THEME.resolve(&THEME.tab, StateFlags::NONE);
        let active = THEME.resolve(&THEME.tab, StateFlags::ACTIVE);
        assert_eq!(inactive.font_weight, 500);
        assert_eq!(active.font_weight, 700);
        assert_eq!(active.color, vars::TEXT);
        assert_eq!(inactive.color, vars::TEXT_MUTED);
    }

    #[test]
    fn font_sizes_below_the_minimum_are_raised() {
        let small = Style {
            font_size: Some(13.0),
            ..Style::EMPTY
        };
        assert_eq!(ComputedStyle::DEFAULT.overlay(&small).font_size, 16.0);
        let fine = Style {
            font_size: Some(18.0),
            ..Style::EMPTY
        };
        assert_eq!(ComputedStyle::DEFAULT.overlay(&fine).font_size, 18.0);
    }

    #[test]
    fn font_sizes_off_the_scale_take_the_nearest_level() {
        assert_eq!(nearest_font_size(15.0), 16.0);
        assert_eq!(nearest_font_size(17.0), 18.0);
        assert_eq!(nearest_font_size(24.0), 22.0);
        assert_eq!(nearest_font_size(25.0), 28.0);
        assert_eq!(nearest_font_size(100.0), 40.0);
        for size in FONT_SCALE {
            assert_eq!(nearest_font_size(size), size);
        }
    }

    #[test]
    fn every_text_of_the_theme_is_on_the_type_scale() {
        for component in [
            &THEME.app,
            &THEME.tab,
            &THEME.clock,
            &THEME.icon_button,
            &THEME.button,
            &THEME.button_secondary,
            &THEME.button_danger,
            &THEME.section_title,
            &THEME.tile,
            &THEME.tile_label,
            &THEME.dock_label,
            &THEME.editor_row,
            &THEME.chip,
            &THEME.panel,
            &THEME.breadcrumb,
            &THEME.settings_item,
            &THEME.menu_item,
            &THEME.menu_note,
            &THEME.menu_button,
            &THEME.menu_button_danger,
            &THEME.keycap,
            &THEME.toast,
            &THEME.brand,
            &THEME.page_title,
            &THEME.page_subtitle,
            &THEME.card_heading,
            &THEME.about_heading,
            &THEME.about_body,
            &THEME.about_license,
            &THEME.frame_date,
        ] {
            for state in [
                StateFlags::NONE,
                StateFlags::FOCUS,
                StateFlags::ACTIVE,
                StateFlags::DISABLED,
            ] {
                let size = THEME.resolve(component, state).font_size;
                assert!(
                    size >= MIN_FONT_SIZE && FONT_SCALE.contains(&size),
                    "{size}"
                );
            }
        }
    }

    #[test]
    fn the_component_boxes_are_on_the_ruler() {
        let components = [
            ("topbar", &THEME.topbar),
            ("icon-button", &THEME.icon_button),
            ("button", &THEME.button),
            ("button-secondary", &THEME.button_secondary),
            ("button-danger", &THEME.button_danger),
            ("dock", &THEME.dock),
            ("dock-label", &THEME.dock_label),
            ("tile", &THEME.tile),
            ("settings-item", &THEME.settings_item),
            ("menu", &THEME.menu),
            ("menu-item", &THEME.menu_item),
            ("menu-button", &THEME.menu_button),
            ("menu-button-danger", &THEME.menu_button_danger),
            ("keycap", &THEME.keycap),
            ("editor-row", &THEME.editor_row),
            ("panel", &THEME.panel),
            ("chip", &THEME.chip),
            ("toast", &THEME.toast),
        ];
        let on_ruler = |name: &str, what: &str, v: f32| {
            assert!(
                v % 4.0 == 0.0,
                "{name} {what} = {v} is off the 4-unit ruler"
            );
        };
        for (name, component) in components {
            let style = THEME.resolve(component, StateFlags::NONE);
            on_ruler(name, "width", style.width.unwrap_or(0.0));
            // The tile height comes from 16:9 (172 x 96.75), the registered exception.
            if name != "tile" {
                on_ruler(name, "height", style.height.unwrap_or(0.0));
            }
            // Corners come from the shape scale (or are square).
            let shapes = [
                0.0,
                vars::SHAPE_MD,
                vars::SHAPE_LG,
                vars::SHAPE_XL,
                vars::SHAPE_FULL,
            ];
            assert!(
                shapes.contains(&style.border_radius),
                "{name} radius = {} is off the shape scale",
                style.border_radius
            );
            on_ruler(name, "gap", style.gap);
            for side in style.padding {
                on_ruler(name, "padding", side);
            }
        }
    }

    #[test]
    fn the_frame_mode_tokens_match_the_design_system() {
        assert_eq!(vars::FONT_DISPLAY, DISPLAY_FONT_SIZE);
        assert_eq!(vars::LINE_DISPLAY, 72.0);
        let shadow = vars::TEXT_SHADOW;
        assert_eq!(
            (shadow.offset_x, shadow.offset_y, shadow.blur, shadow.spread),
            (0.0, 2.0, 12.0, 0.0)
        );
        assert_eq!(shadow.color, Color::rgba(0, 0, 0, 153));
        assert_eq!(vars::FRAME_FADE_OUT.duration_ms, 450.0);
        assert_eq!(
            vars::FRAME_FADE_OUT.curve,
            Curve::CubicBezier(0.2, 0.0, 0.0, 1.0)
        );
        assert_eq!(vars::FRAME_FADE_IN.duration_ms, 250.0);
        assert_eq!(vars::FRAME_SHIFT, 16.0);
        assert_eq!(
            vars::FRAME_FADE_IN.curve,
            Curve::CubicBezier(0.0, 0.0, 0.0, 1.0)
        );
        // The time is on the display level and the date on the primary one, both weight 500.
        let clock = THEME.resolve(&THEME.frame_clock, StateFlags::NONE);
        assert_eq!(
            (clock.font_size, clock.line_height, clock.font_weight),
            (64.0, 72.0, 500)
        );
        assert_eq!(clock.color, vars::TEXT);
        let date = THEME.resolve(&THEME.frame_date, StateFlags::NONE);
        assert_eq!(
            (date.font_size, date.line_height, date.font_weight),
            (22.0, 28.0, 500)
        );
        assert_eq!(date.color, vars::TEXT);
        // Only the frame clock may use the display level.
        assert_eq!(nearest_font_size(64.0), 64.0);
    }

    #[test]
    fn the_type_scale_matches_the_design_system() {
        assert_eq!(
            [
                vars::FONT_CAPTION,
                vars::FONT_LABEL,
                vars::FONT_BODY,
                vars::FONT_PRIMARY,
                vars::FONT_BRAND,
                vars::FONT_TITLE,
            ],
            FONT_SCALE
        );
        let size = |c: &ComponentTheme| THEME.resolve(c, StateFlags::NONE).font_size;
        assert_eq!(size(&THEME.page_title), 40.0);
        assert_eq!(size(&THEME.brand), 28.0);
        // The clock matches the wordmark, at the other end of the top bar.
        assert_eq!(size(&THEME.clock), 28.0);
        for c in [&THEME.tab, &THEME.editor_row, &THEME.about_heading] {
            assert_eq!(size(c), 22.0);
        }
        for c in [
            &THEME.tile_label,
            &THEME.chip,
            &THEME.panel,
            &THEME.breadcrumb,
        ] {
            assert_eq!(size(c), 18.0);
        }
        assert_eq!(size(&THEME.card_heading), 16.0);
        assert_eq!(size(&THEME.about_license), 16.0);
    }

    #[test]
    fn disabled_wins_over_focus_and_active() {
        let state = StateFlags {
            focus: true,
            active: true,
            disabled: true,
        };
        let button = THEME.resolve(&THEME.button, state);
        assert_eq!(button.opacity, 0.4);
    }

    #[test]
    fn components_inherit_text_from_app_but_not_boxes() {
        let toast = THEME.resolve(&THEME.toast, StateFlags::NONE);
        assert_eq!(toast.color, vars::TEXT);
        // `.app` sets a background, but it is not inherited.
        let tab = THEME.resolve(&THEME.tab, StateFlags::NONE);
        assert!(tab.background.is_none());
    }

    #[test]
    fn the_dock_is_a_translucent_rounded_bar_with_a_light_ring() {
        let dock = THEME.resolve(&THEME.dock, StateFlags::NONE);
        let Some(Paint::Solid(background)) = dock.background else {
            panic!("the dock has a solid translucent background");
        };
        assert_eq!((background.r, background.g, background.b), (15, 23, 30));
        assert!(
            background.a > 0 && background.a < 255,
            "translucent: {}",
            background.a
        );
        assert!(dock.border_radius >= 16.0);
        assert!(dock.outline.is_some_and(|o| o.width == 1.0));
        assert!(dock.box_shadow.is_some());
    }

    #[test]
    fn the_dock_label_is_a_readable_bubble() {
        let label = THEME.resolve(&THEME.dock_label, StateFlags::NONE);
        assert!(label.background.is_some() && label.border_radius > 0.0);
        assert_eq!(label.color, vars::TEXT);
        assert!(label.font_size >= MIN_FONT_SIZE);
        assert!(label.padding[0] > 0.0 && label.padding[1] > 0.0);
    }

    #[test]
    fn the_color_roles_are_the_primary_blue_and_the_secondary_light_neutral() {
        assert_eq!(vars::PRIMARY, Color::rgb(0x4D, 0xB3, 0xFF));
        assert_eq!(vars::ON_PRIMARY, vars::BG);
        assert_eq!(vars::SECONDARY, Color::rgb(0xF1, 0xF4, 0xF9));
        // The old names are aliases of the roles, so older themes and code keep working.
        assert_eq!(vars::ACCENT, vars::PRIMARY);
        assert_eq!(vars::ON_ACCENT, vars::ON_PRIMARY);
        // The text is the secondary color.
        assert_eq!(vars::TEXT, vars::SECONDARY);
    }

    #[test]
    fn the_m3_color_roles_are_aliases_of_the_lume_tokens() {
        for (role, alias, token) in [
            (
                "surface-container-lowest",
                vars::SURFACE_CONTAINER_LOWEST,
                vars::BG,
            ),
            (
                "surface-container-low",
                vars::SURFACE_CONTAINER_LOW,
                vars::SURFACE,
            ),
            (
                "surface-container",
                vars::SURFACE_CONTAINER,
                vars::SURFACE_ROW,
            ),
            (
                "surface-container-high",
                vars::SURFACE_CONTAINER_HIGH,
                vars::SURFACE_FOCUS,
            ),
            ("on-surface", vars::ON_SURFACE, vars::TEXT),
            (
                "on-surface-variant",
                vars::ON_SURFACE_VARIANT,
                vars::TEXT_MUTED,
            ),
            ("outline", vars::OUTLINE, vars::BORDER),
            ("error", vars::ERROR, vars::MENU_DANGER),
            ("error-container", vars::ERROR_CONTAINER, vars::DANGER_BG),
            (
                "on-error-container",
                vars::ON_ERROR_CONTAINER,
                vars::DANGER_FG,
            ),
            ("inverse-surface", vars::INVERSE_SURFACE, vars::MENU_SURFACE),
            (
                "inverse-on-surface",
                vars::INVERSE_ON_SURFACE,
                vars::MENU_TEXT,
            ),
        ] {
            assert_eq!(alias, token, "--{role}");
        }
    }

    /// HCT tone of a color: its CIELAB lightness L*, from 0 to 100.
    fn tone(c: Color) -> f32 {
        let y = crate::catalog::color::luminance(c);
        if y <= 216.0 / 24389.0 {
            y * 24389.0 / 27.0
        } else {
            116.0 * y.cbrt() - 16.0
        }
    }

    fn contrast_ratio(a: Color, b: Color) -> f32 {
        let (a, b) = (
            crate::catalog::color::luminance(a) + 0.05,
            crate::catalog::color::luminance(b) + 0.05,
        );
        a.max(b) / a.min(b)
    }

    /// The tone rule of the design system: a text is at least 50 tones away from its background
    /// (4.5:1), an outline or graphic at least 40 (3:1). Half a tone of slack absorbs the rounding of
    /// the hex. Left out: `--text-disabled`, the top bar over the wallpaper (not a palette, author's
    /// decision) and the 2 px `--border` of `.button-secondary`, which is decorative (the button is
    /// told by its text, as in WCAG 1.4.11).
    #[test]
    fn the_pairs_of_the_components_keep_the_tone_distance() {
        let dark = [
            ("bg", vars::BG),
            ("surface", vars::SURFACE),
            ("surface-row", vars::SURFACE_ROW),
            ("surface-focus", vars::SURFACE_FOCUS),
            ("control", vars::CONTROL),
        ];
        let mut texts = vec![];
        for (fg_name, fg) in [
            ("text", vars::TEXT),
            ("text-soft", vars::TEXT_SOFT),
            ("text-muted", vars::TEXT_MUTED),
        ] {
            for (bg_name, bg) in dark {
                texts.push((fg_name, fg, bg_name, bg));
            }
        }
        texts.extend([
            ("danger-fg", vars::DANGER_FG, "danger-bg", vars::DANGER_BG),
            (
                "menu-text",
                vars::MENU_TEXT,
                "menu-surface",
                vars::MENU_SURFACE,
            ),
            (
                "menu-text-muted",
                vars::MENU_TEXT_MUTED,
                "menu-surface",
                vars::MENU_SURFACE,
            ),
            (
                "menu-danger",
                vars::MENU_DANGER,
                "menu-surface",
                vars::MENU_SURFACE,
            ),
            ("on-primary", vars::ON_PRIMARY, "primary", vars::PRIMARY),
        ]);
        for (fg_name, fg, bg_name, bg) in texts {
            let distance = (tone(fg) - tone(bg)).abs();
            assert!(
                distance >= 49.5,
                "--{fg_name} on --{bg_name}: {distance:.1} tones"
            );
            let ratio = contrast_ratio(fg, bg);
            assert!(ratio >= 4.5, "--{fg_name} on --{bg_name}: {ratio:.2}:1");
        }

        let mut outlines: Vec<_> = dark
            .iter()
            .map(|&(bg_name, bg)| ("primary", vars::PRIMARY, bg_name, bg))
            .collect();
        outlines.extend([
            (
                "menu-text-muted",
                vars::MENU_TEXT_MUTED,
                "menu-surface",
                vars::MENU_SURFACE,
            ),
            (
                "menu-danger",
                vars::MENU_DANGER,
                "menu-surface",
                vars::MENU_SURFACE,
            ),
        ]);
        for (fg_name, fg, bg_name, bg) in outlines {
            let distance = (tone(fg) - tone(bg)).abs();
            assert!(
                distance >= 39.5,
                "outline --{fg_name} on --{bg_name}: {distance:.1} tones"
            );
            let ratio = contrast_ratio(fg, bg);
            assert!(
                ratio >= 3.0,
                "outline --{fg_name} on --{bg_name}: {ratio:.2}:1"
            );
        }
    }

    #[test]
    fn the_tone_of_a_color_is_its_lightness() {
        assert!(tone(Color::rgb(0, 0, 0)).abs() < 0.01);
        assert!((tone(Color::rgb(255, 255, 255)) - 100.0).abs() < 0.01);
        // The palette comments in the theme name the tone each hex was generated for.
        assert!((tone(vars::SURFACE) - 10.0).abs() < 0.5);
        assert!((tone(vars::TEXT_MUTED) - 75.0).abs() < 0.5);
    }

    #[test]
    fn every_focus_outline_of_the_default_theme_is_the_primary_color() {
        for (name, component) in [
            ("tile", &THEME.tile),
            ("settings-item", &THEME.settings_item),
            ("editor-row", &THEME.editor_row),
            ("chip", &THEME.chip),
            ("button", &THEME.button),
            ("button-secondary", &THEME.button_secondary),
            ("button-danger", &THEME.button_danger),
            ("icon-button", &THEME.icon_button),
        ] {
            let focused = THEME.resolve(component, StateFlags::FOCUS);
            let outline = focused
                .outline
                .unwrap_or_else(|| panic!("{name} has no focus outline"));
            assert_eq!(outline.color, vars::PRIMARY, "{name}");
        }
    }

    #[test]
    fn the_primary_button_is_faded_until_it_has_the_focus() {
        let rest = THEME.resolve(&THEME.button, StateFlags::NONE);
        assert_eq!(rest.background, Some(Paint::Solid(vars::CONTROL)));
        assert_eq!(rest.color, vars::TEXT_MUTED);
        let focus = THEME.resolve(&THEME.button, StateFlags::FOCUS);
        assert_eq!(focus.background, Some(Paint::Solid(vars::PRIMARY)));
        assert_eq!(focus.color, vars::ON_PRIMARY);
        // The ring stands off the fill, so the primary color still shows against the background.
        assert!(focus.outline_offset >= 4.0);
    }

    #[test]
    fn variables_become_typed_constants() {
        assert_eq!(vars::ACCENT, Color::rgb(0x4D, 0xB3, 0xFF));
        assert_eq!(vars::BRAND_NETFLIX, Color::rgb(0xB3, 0x12, 0x1C));
        assert_eq!(vars::TAB_UNDERLINE, 2.0);
        assert_eq!(vars::RADIUS, 12.0);
    }

    #[test]
    fn only_the_floating_layers_cast_a_shadow_one_elevation_each() {
        // (offset y, blur, alpha) of --elevation-1, -2 and -3.
        let level =
            |s: Option<Shadow>| s.map(|s| (s.offset_x, s.offset_y, s.blur, s.spread, s.color));
        let black = |a: f32| Color {
            a: (a * 255.0).round() as u8,
            ..Color::rgb(0, 0, 0)
        };
        let elevation_1 = Some((0.0, 4.0, 24.0, 0.0, black(0.45)));
        let elevation_2 = Some((0.0, 8.0, 24.0, 0.0, black(0.4)));
        let elevation_3 = Some((0.0, 16.0, 40.0, 0.0, black(0.45)));
        let floating = [
            ("menu", &THEME.menu, elevation_1),
            ("toast", &THEME.toast, elevation_2),
            ("dock", &THEME.dock, elevation_3),
        ];
        for (name, component, want) in floating {
            let style = THEME.resolve(component, StateFlags::NONE);
            assert_eq!(level(style.box_shadow), want, "{name}");
        }
        for (name, component) in [
            ("tile", &THEME.tile),
            ("tile-label", &THEME.tile_label),
            ("settings-item", &THEME.settings_item),
            ("editor-row", &THEME.editor_row),
            ("panel", &THEME.panel),
            ("menu-item", &THEME.menu_item),
            ("button", &THEME.button),
            ("chip", &THEME.chip),
            ("icon-button", &THEME.icon_button),
            ("dock-label", &THEME.dock_label),
        ] {
            for state in [StateFlags::NONE, StateFlags::FOCUS, StateFlags::ACTIVE] {
                let style = THEME.resolve(component, state);
                assert!(style.box_shadow.is_none(), "{name} {state:?} has a shadow");
            }
        }
    }

    #[test]
    fn the_transitions_use_the_m3_motion_tokens() {
        let standard_decelerate = Curve::CubicBezier(0.0, 0.0, 0.0, 1.0);
        let emphasized_decelerate = Curve::CubicBezier(0.05, 0.7, 0.1, 1.0);
        // The scale: 50 to 600 ms in steps of 50.
        let scale = [
            vars::DURATION_SHORT1,
            vars::DURATION_SHORT2,
            vars::DURATION_SHORT3,
            vars::DURATION_SHORT4,
            vars::DURATION_MEDIUM1,
            vars::DURATION_MEDIUM2,
            vars::DURATION_MEDIUM3,
            vars::DURATION_MEDIUM4,
            vars::DURATION_LONG1,
            vars::DURATION_LONG2,
            vars::DURATION_LONG3,
            vars::DURATION_LONG4,
        ];
        for (i, step) in scale.iter().enumerate() {
            assert_eq!(step.duration_ms, 50.0 * (i + 1) as f32);
        }
        // A response to the remote decelerates; what comes in decelerates with emphasis.
        assert_eq!(
            vars::FOCUS_TIME.duration_ms,
            vars::DURATION_SHORT3.duration_ms
        );
        assert_eq!(vars::FOCUS_TIME.curve, standard_decelerate);
        for (name, t) in [
            ("menu-in", vars::MENU_IN),
            ("icon-in", vars::ICON_IN),
            ("splash-logo-in", vars::SPLASH_LOGO_IN),
        ] {
            assert_eq!(t.curve, emphasized_decelerate, "--{name}");
        }
        assert_eq!(vars::SPLASH_REVEAL_WARM.duration_ms, 350.0);
        // The author's exceptions.
        assert_eq!(vars::TAB_FADE.duration_ms, 180.0);
        assert_eq!(
            (vars::DOCK_REORDER.duration_ms, vars::DOCK_REORDER.curve),
            (240.0, Curve::EaseInOut)
        );
        // Every focus transition of the components is --focus-time.
        let tile = THEME.resolve(&THEME.tile, StateFlags::NONE);
        assert_eq!(tile.transition, Some(vars::FOCUS_TIME));
    }

    #[test]
    fn every_type_level_is_a_package_of_size_line_height_and_tracking() {
        let levels = [
            (vars::FONT_TITLE, vars::LINE_TITLE, vars::TRACKING_TITLE),
            (vars::FONT_BRAND, vars::LINE_BRAND, vars::TRACKING_BRAND),
            (
                vars::FONT_PRIMARY,
                vars::LINE_PRIMARY,
                vars::TRACKING_PRIMARY,
            ),
            (vars::FONT_BODY, vars::LINE_BODY, vars::TRACKING_BODY),
            (vars::FONT_LABEL, vars::LINE_LABEL, vars::TRACKING_LABEL),
            (
                vars::FONT_CAPTION,
                vars::LINE_CAPTION,
                vars::TRACKING_CAPTION,
            ),
        ];
        assert_eq!(
            levels.map(|(size, line, _)| (size, line)),
            [
                (40.0, 48.0),
                (28.0, 36.0),
                (22.0, 28.0),
                (20.0, 28.0),
                (18.0, 24.0),
                (16.0, 24.0)
            ]
        );
        for (size, line, _) in levels {
            assert!(line % 4.0 == 0.0 && line > size, "{size}/{line}");
        }
        // Every text component takes the line height of its level; the spacing it had is kept.
        let line_of = |size: f32| levels.iter().find(|l| l.0 == size).unwrap().1;
        for (name, component) in [
            ("app", &THEME.app),
            ("brand", &THEME.brand),
            ("clock", &THEME.clock),
            ("tab", &THEME.tab),
            ("tile-label", &THEME.tile_label),
            ("page-title", &THEME.page_title),
            ("card-heading", &THEME.card_heading),
            ("about-body", &THEME.about_body),
            ("about-license", &THEME.about_license),
            ("toast", &THEME.toast),
        ] {
            let style = THEME.resolve(component, StateFlags::NONE);
            assert_eq!(style.line_height, line_of(style.font_size), "{name}");
        }
        let tracking = |c| THEME.resolve(c, StateFlags::NONE).letter_spacing;
        assert_eq!(tracking(&THEME.brand), -0.5);
        assert_eq!(tracking(&THEME.page_title), -0.8);
        assert_eq!(tracking(&THEME.card_heading), vars::TRACKING_CAPS);
        assert_eq!(tracking(&THEME.clock), 0.0);
    }

    #[test]
    fn the_corners_follow_the_m3_shape_scale() {
        assert_eq!(
            (vars::SHAPE_MD, vars::SHAPE_LG, vars::SHAPE_XL),
            (12.0, 20.0, 28.0)
        );
        assert_eq!(vars::RADIUS, vars::SHAPE_MD);
        const { assert!(vars::SHAPE_FULL >= 1000.0, "a pill: drawn as half the box") };
        // The context menu is a large card; its items are medium.
        let menu = THEME.resolve(&THEME.menu, StateFlags::NONE);
        let item = THEME.resolve(&THEME.menu_item, StateFlags::FOCUS);
        assert_eq!(menu.border_radius, vars::SHAPE_LG);
        assert_eq!(item.border_radius, vars::SHAPE_MD);
        assert_eq!(
            THEME.resolve(&THEME.dock, StateFlags::NONE).border_radius,
            vars::SHAPE_XL
        );
        for chip in [&THEME.chip, &THEME.keycap, &THEME.icon_button] {
            assert_eq!(
                THEME.resolve(chip, StateFlags::NONE).border_radius,
                vars::SHAPE_FULL
            );
        }
    }

    #[test]
    fn known_app_colors_have_readable_white_text() {
        // White text must keep a contrast of at least 4.5:1 on every brand color.
        fn luminance(c: Color) -> f32 {
            let f = |v: u8| {
                let v = f32::from(v) / 255.0;
                if v <= 0.03928 {
                    v / 12.92
                } else {
                    ((v + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * f(c.r) + 0.7152 * f(c.g) + 0.0722 * f(c.b)
        }
        let contrast = |c: Color| 1.05 / (luminance(c) + 0.05);
        for (name, c) in [
            ("netflix", vars::BRAND_NETFLIX),
            ("youtube", vars::BRAND_YOUTUBE),
            ("prime video", vars::BRAND_PRIME_VIDEO),
            ("disney+", vars::BRAND_DISNEY_PLUS),
            ("max", vars::BRAND_MAX),
            ("spotify", vars::BRAND_SPOTIFY),
            ("globoplay", vars::BRAND_GLOBOPLAY),
            ("play store", vars::BRAND_PLAY_STORE),
            ("chrome", vars::BRAND_CHROME),
        ] {
            assert!(contrast(c) >= 4.5, "{name}: contrast {:.2}", contrast(c));
        }
    }

    #[test]
    fn the_text_on_the_light_card_is_readable() {
        fn luminance(c: Color) -> f32 {
            let f = |v: u8| {
                let v = f32::from(v) / 255.0;
                if v <= 0.03928 {
                    v / 12.92
                } else {
                    ((v + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * f(c.r) + 0.7152 * f(c.g) + 0.0722 * f(c.b)
        }
        let contrast = |a: Color, b: Color| {
            let (a, b) = (luminance(a) + 0.05, luminance(b) + 0.05);
            a.max(b) / a.min(b)
        };
        for (name, c) in [
            ("menu-text", vars::MENU_TEXT),
            ("menu-text-muted", vars::MENU_TEXT_MUTED),
            ("menu-danger", vars::MENU_DANGER),
        ] {
            let ratio = contrast(c, vars::MENU_SURFACE);
            assert!(ratio >= 4.5, "{name}: contrast {ratio:.2}");
        }
        // The primary fill of a focused button keeps its dark text readable.
        assert!(contrast(vars::ON_PRIMARY, vars::PRIMARY) >= 4.5);
    }

    #[test]
    fn the_edge_softness_of_the_theme_reaches_the_renderer_at_every_resolution() {
        // Pixels of the render buffer, the same at 720p and 1080p, from 1 to 1.5 (design-system).
        assert!((1.0..=1.5).contains(&vars::EDGE_SOFTNESS));
        for (width, height) in [(1280, 720), (1920, 1080)] {
            let viewport = crate::display::Display::new(width, height).viewport();
            assert_eq!(viewport.edge_softness, vars::EDGE_SOFTNESS);
        }
    }

    #[test]
    fn accent_color_round_trips_all_presets() {
        assert_eq!(AccentColor::default(), AccentColor::Blue);
        assert_eq!(AccentColor::ALL.len(), 11);
        let mut string_ids = Vec::with_capacity(AccentColor::ALL.len());
        for accent in AccentColor::ALL {
            assert_eq!(AccentColor::from_str(accent.as_str()), Some(accent));
            let palette = accent.palette();
            assert!(
                palette.primary_hex.starts_with('#') && palette.primary_hex.len() == 7,
                "{accent:?}: {}",
                palette.primary_hex
            );
            let id = accent.title_string_id();
            assert!(
                !string_ids.contains(&id),
                "duplicate StringId for {accent:?}"
            );
            string_ids.push(id);
        }
        assert_eq!(AccentColor::from_str("unknown"), None);
        assert_eq!(AccentColor::from_str(""), None);
    }

    #[test]
    fn accent_palettes_meet_wcag_contrast() {
        fn blend_over(fg: Color, bg: Color) -> Color {
            let alpha = f32::from(fg.a) / 255.0;
            let mix = |f: u8, b: u8| -> u8 {
                (f32::from(f) * alpha + f32::from(b) * (1.0 - alpha))
                    .round()
                    .clamp(0.0, 255.0) as u8
            };
            Color::rgb(mix(fg.r, bg.r), mix(fg.g, bg.g), mix(fg.b, bg.b))
        }

        let dark_surfaces = [
            ("bg", vars::BG),
            ("surface", vars::SURFACE),
            ("surface-row", vars::SURFACE_ROW),
            ("surface-focus", vars::SURFACE_FOCUS),
            ("control", vars::CONTROL),
        ];

        for accent in AccentColor::ALL {
            let p = accent.palette();
            let text_ratio = contrast_ratio(p.on_primary, p.primary);
            assert!(
                text_ratio >= 4.5,
                "{accent:?} on_primary/primary contrast {text_ratio:.2}:1 < 4.5:1"
            );
            let menu_ratio = contrast_ratio(p.menu_focus_fg, p.menu_focus_bg);
            assert!(
                menu_ratio >= 4.5,
                "{accent:?} menu_focus_fg/menu_focus_bg contrast {menu_ratio:.2}:1 < 4.5:1"
            );
            for (surface_name, bg) in dark_surfaces {
                let effective_ring = match p.contrast_ring {
                    Some(ring) => blend_over(ring, bg),
                    None => p.primary,
                };
                let ring_ratio = contrast_ratio(effective_ring, bg);
                assert!(
                    ring_ratio >= 3.0,
                    "{accent:?} focus ring on --{surface_name} contrast {ring_ratio:.2}:1 < 3.0:1"
                );
            }
        }
    }

    #[test]
    fn theme_with_accent_updates_primary_and_light_card_components() {
        assert_eq!(Theme::for_accent(AccentColor::Blue), THEME);

        let white = Theme::for_accent(AccentColor::White);
        let wp = AccentColor::White.palette();
        assert_eq!(
            white.resolve(&white.button, StateFlags::FOCUS).background,
            Some(Paint::Solid(wp.primary))
        );
        assert_eq!(
            white.resolve(&white.button, StateFlags::FOCUS).color,
            wp.on_primary
        );
        assert_eq!(
            white
                .resolve(&white.settings_item, StateFlags::FOCUS)
                .background,
            Some(Paint::Solid(wp.primary))
        );
        assert_eq!(
            white.resolve(&white.chip, StateFlags::ACTIVE).background,
            Some(Paint::Solid(wp.primary))
        );
        for component in [
            &white.icon_button,
            &white.button,
            &white.button_secondary,
            &white.button_danger,
            &white.tile,
            &white.settings_item,
            &white.editor_row,
            &white.chip,
        ] {
            let outline = white.resolve(component, StateFlags::FOCUS).outline.unwrap();
            assert_eq!(outline.color, wp.primary);
        }
        for menu_component in [
            &white.menu_item,
            &white.menu_button,
            &white.menu_button_danger,
        ] {
            let style = white.resolve(menu_component, StateFlags::FOCUS);
            assert_eq!(style.background, Some(Paint::Solid(SUPPORT_GRAY)));
            assert_eq!(style.color, Color::rgb(0xF1, 0xF4, 0xF9));
        }

        let gray = Theme::for_accent(AccentColor::Gray);
        let gp = AccentColor::Gray.palette();
        assert_eq!(gp.primary, Color::rgb(0x9A, 0xA0, 0xA6));
        assert_eq!(gp.on_primary, Color::rgb(0x0C, 0x17, 0x1F));
        assert_eq!(gp.contrast_ring, None);
        for component in [&gray.button, &gray.settings_item] {
            let style = gray.resolve(component, StateFlags::FOCUS);
            assert_eq!(style.background, Some(Paint::Solid(gp.primary)));
            assert_eq!(style.color, gp.on_primary);
        }
        for menu_component in [&gray.menu_item, &gray.menu_button, &gray.menu_button_danger] {
            let style = gray.resolve(menu_component, StateFlags::FOCUS);
            assert_eq!(style.background, Some(Paint::Solid(SUPPORT_GRAY)));
            assert_eq!(style.color, Color::rgb(0xF1, 0xF4, 0xF9));
        }

        let black = Theme::for_accent(AccentColor::Black);
        let bp = AccentColor::Black.palette();
        assert_eq!(bp.on_primary, Color::rgb(0xF1, 0xF4, 0xF9));
        assert_eq!(bp.contrast_ring, Some(Color::rgba(255, 255, 255, 115)));
        for component in [
            &black.button,
            &black.settings_item,
            &black.menu_item,
            &black.menu_button,
            &black.menu_button_danger,
        ] {
            let style = black.resolve(component, StateFlags::FOCUS);
            assert_eq!(style.background, Some(Paint::Solid(bp.primary)));
            assert_eq!(style.color, Color::rgb(0xF1, 0xF4, 0xF9));
        }
        let chip_active = black.resolve(&black.chip, StateFlags::ACTIVE);
        assert_eq!(chip_active.background, Some(Paint::Solid(bp.primary)));
        assert_eq!(chip_active.color, Color::rgb(0xF1, 0xF4, 0xF9));
    }
}
