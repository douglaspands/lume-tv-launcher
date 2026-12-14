//! The picture frame ("Modo quadro"): after a while without keys on the Home screen, the interface
//! fades out and only the wallpaper stays, with an optional clock. Any key brings the interface
//! back as it was, and does nothing else.
//!
//! It is not a screen: the screen, the focus and the scrolling never change, so the interface comes
//! back exactly as it was without saving anything. It is a presentation over the Home screen: one
//! opacity that the top bar, the dock and the rest of the Home screen are drawn with.

use super::painter::Painter;
use super::{splash, Anim, LumeApp, Screen, Tab};
use crate::home::config::{FrameAfter, FrameClock, FrameClockPosition};
use crate::i18n::{Arg, StringId};
use crate::render::Rect;
use crate::theme::{vars, StateFlags};

/// Where the picture frame is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum FrameState {
    /// The interface is on screen.
    #[default]
    Off,
    /// The interface is fading out (`--frame-fade-out`).
    FadingOut,
    /// Only the wallpaper (and the frame clock) is on screen.
    On,
    /// The interface is coming back (`--frame-fade-in`).
    FadingIn,
}

/// The frame clock block: left or right edge of the corners.
const FRAME_LEFT: f32 = 64.0;
const FRAME_RIGHT: f32 = 1216.0;
/// Where the ink of the time starts at the top corners.
const FRAME_INK_TOP: f32 = 56.0;
/// The last baseline of the block at the bottom corners.
const FRAME_LAST_BASELINE: f32 = 664.0;
/// The center of the canvas, for the centered clock.
const FRAME_CENTER_X: f32 = 640.0;
const FRAME_CENTER_Y: f32 = 360.0;
/// From the baseline of the time to the baseline of the date.
const FRAME_DATE_GAP: f32 = 44.0;

impl LumeApp {
    /// Whether the Home screen is where the picture frame can start: the Home screen on its dock
    /// stage, with nothing over it, after the splash and on screen.
    pub(super) fn frame_eligible(&self) -> bool {
        if self.frame_after_ms().is_none()
            || !self.foreground
            || self.phase != splash::Phase::Normal
            || self.screen != Screen::Main(Tab::Home)
            || self.context_menu.is_some()
            || self.dock_move.is_some()
            || self.toast.is_some()
        {
            return false;
        }
        // In `Peek` the grid shares the Home screen: only the dock stage counts.
        !(self.is_peek_mode()
            && (self.scroll_y > 0.0
                || self
                    .focus
                    .current_id()
                    .is_some_and(|id| id >= super::ids::GRID_BASE)))
    }

    /// When the picture frame starts, while it is waiting for it.
    pub(super) fn frame_deadline(&self) -> Option<u64> {
        if self.frame != FrameState::Off || !self.frame_eligible() {
            return None;
        }
        self.frame_after_ms()
            .map(|after| self.last_input_ms + after)
    }

    /// The idle time before the picture frame, `None` when it is off.
    fn frame_after_ms(&self) -> Option<u64> {
        match self.config.frame.after {
            FrameAfter::Off => None,
            after => self.frame_after_override.or(after.millis()),
        }
    }

    /// Replaces the idle time of the chosen option (the desktop harness tries the picture frame in
    /// seconds with it; the TV never calls it).
    #[doc(hidden)]
    pub fn set_frame_after_ms(&mut self, ms: Option<u64>) {
        self.frame_after_override = ms;
    }

    /// Puts the picture frame on at once, faded out (for screenshots).
    #[doc(hidden)]
    pub fn force_frame(&mut self) {
        self.frame = FrameState::On;
        self.anim.set(Anim::FrameUi, 0.0);
    }

    /// Whether nothing visible changes when the minute turns: the picture frame is on, without
    /// a clock. Then the loop does not wake up for the minute.
    pub(crate) fn frame_hides_minute(&self) -> bool {
        self.frame == FrameState::On && self.config.frame.clock == FrameClock::Hidden
    }

    /// Whether the picture frame is on or starting (a key then only wakes the interface up).
    pub fn frame_active(&self) -> bool {
        matches!(self.frame, FrameState::FadingOut | FrameState::On)
    }

    /// A key arrived. Restarts the count and, while the picture frame is on or starting, brings
    /// the interface back from where it is: `true` when the key is used up by that.
    pub(super) fn frame_key(&mut self, now_ms: u64) -> bool {
        self.last_input_ms = now_ms;
        if !self.frame_active() {
            return false;
        }
        self.frame = FrameState::FadingIn;
        let from = self.ui_opacity();
        self.anim
            .animate_to(Anim::FrameUi, from, 1.0, now_ms, Some(vars::FRAME_FADE_IN));
        true
    }

    /// The picture frame ends at once (lume leaves the screen, or the screen turns off).
    pub(super) fn frame_reset(&mut self) {
        self.frame = FrameState::Off;
        self.frame_preview = false;
        self.anim.set(Anim::FrameUi, 1.0);
    }

    /// Shows the picture frame at once over the editor, with the choices made: it fades in as
    /// the real one, and any key brings the editor back.
    pub(super) fn start_frame_preview(&mut self, now_ms: u64) {
        self.frame_preview = true;
        self.frame = FrameState::FadingOut;
        let from = self.ui_opacity();
        self.anim
            .animate_to(Anim::FrameUi, from, 0.0, now_ms, Some(vars::FRAME_FADE_OUT));
    }

    /// Restarts the count from `now_ms`.
    pub(super) fn frame_restart(&mut self, now_ms: u64) {
        self.last_input_ms = now_ms;
    }

    /// How visible the interface is: 1.0 normally, 0.0 in the picture frame.
    pub(super) fn ui_opacity(&self) -> f32 {
        self.anim.get(Anim::FrameUi, 1.0, self.now_ms)
    }

    /// Moves the picture frame along at the start of a frame.
    pub(super) fn frame_step(&mut self, now_ms: u64) {
        let fading = self
            .anim
            .is_animating_where(now_ms, |k| *k == Anim::FrameUi);
        match self.frame {
            FrameState::Off => {
                if !self.frame_eligible() {
                    // A menu, a message or another screen: the count starts when it is gone.
                    self.last_input_ms = now_ms;
                } else if self.frame_deadline().is_some_and(|at| now_ms >= at) {
                    self.frame = FrameState::FadingOut;
                    // The resting value is 1.0, so the faded out interface is never pruned.
                    self.anim.animate_to(
                        Anim::FrameUi,
                        1.0,
                        0.0,
                        now_ms,
                        Some(vars::FRAME_FADE_OUT),
                    );
                }
            }
            FrameState::FadingOut if !fading => self.frame = FrameState::On,
            FrameState::FadingIn if !fading => {
                self.frame = FrameState::Off;
                self.frame_preview = false;
            }
            _ => {}
        }
    }

    /// Fades the Home screen drawn since `start` (top bar, dock, focused name, the hints of the
    /// tabless modes) by the opacity of the interface. Fully faded, it is not drawn at all.
    pub(super) fn fade_ui(&mut self, p: &mut Painter, start: usize) {
        let opacity = self.ui_opacity();
        // The preview over the editor only fades: the editor draws at half the rate on the TV,
        // where moving it would judder.
        if opacity < 1.0 && !self.frame_preview {
            // The top bar rises and the rest sinks as they fade, and they settle back on return.
            let shift = vars::FRAME_SHIFT * (1.0 - opacity);
            let bar = self.bar_start.unwrap_or(p.list.len());
            p.list.translate_range(start, bar, shift);
            p.list.translate_range(bar, p.list.len(), -shift);
        }
        if opacity <= 0.0 {
            p.list.truncate(start);
            self.bar_start = None;
        } else if opacity < 1.0 {
            p.list.fade_from(start, opacity);
        }
    }

    /// Where the frame clock is now: the fixed place, or the corner of this minute when cycling.
    pub(super) fn frame_clock_position(&self) -> Option<FrameClockPosition> {
        match self.config.frame.clock {
            FrameClock::Hidden => None,
            FrameClock::Fixed => Some(self.config.frame.position),
            FrameClock::Cycle => {
                let corners = FrameClockPosition::CYCLE;
                Some(corners[(self.clock.local_minutes() % corners.len() as u64) as usize])
            }
        }
    }

    /// The local date in words: "domingo, 13 de dezembro", "Sunday, December 13".
    pub(super) fn frame_date_text(&self) -> String {
        const WEEKDAYS: [StringId; 7] = [
            StringId::WeekdaySunday,
            StringId::WeekdayMonday,
            StringId::WeekdayTuesday,
            StringId::WeekdayWednesday,
            StringId::WeekdayThursday,
            StringId::WeekdayFriday,
            StringId::WeekdaySaturday,
        ];
        const MONTHS: [StringId; 12] = [
            StringId::MonthJanuary,
            StringId::MonthFebruary,
            StringId::MonthMarch,
            StringId::MonthApril,
            StringId::MonthMay,
            StringId::MonthJune,
            StringId::MonthJuly,
            StringId::MonthAugust,
            StringId::MonthSeptember,
            StringId::MonthOctober,
            StringId::MonthNovember,
            StringId::MonthDecember,
        ];
        let date = self.clock.local_date();
        let t = &self.translator;
        let weekday = t.get(WEEKDAYS[date.weekday as usize % 7]);
        let month = t.get(MONTHS[(date.month as usize + 11) % 12]);
        t.format(
            StringId::FrameDate,
            &[
                Arg::Str(&weekday),
                Arg::Int(i64::from(date.day)),
                Arg::Str(&month),
            ],
        )
    }

    /// Draws the frame clock: the time and, when chosen, the date under it, with `--text-shadow`,
    /// as visible as the interface is not.
    pub(super) fn draw_frame_clock(&mut self, p: &mut Painter) {
        let opacity = 1.0 - self.ui_opacity();
        let Some(position) = self.frame_clock_position() else {
            return;
        };
        if opacity <= 0.0 {
            return;
        }
        for (text, rect, style) in self.frame_clock_layout(p, position) {
            // The ink, roughly: from the baseline up by the font size.
            let ink = Rect::new(
                rect.x,
                rect.y - style.font_size,
                rect.w,
                style.font_size * 1.2,
            );
            let shadow = self.shadow_strength(ink);
            p.text_shadowed(&text, rect.x, rect.y, &style, opacity, shadow);
        }
    }

    /// The lines of the frame clock: text, pen start and baseline (`Rect::x`, `Rect::y`; the width
    /// is the advance) and style.
    pub(super) fn frame_clock_layout(
        &self,
        p: &mut Painter,
        position: FrameClockPosition,
    ) -> Vec<(String, Rect, crate::theme::ComputedStyle)> {
        use FrameClockPosition::*;
        let time_style = p.style(|t| &t.frame_clock, StateFlags::NONE);
        let date_style = p.style(|t| &t.frame_date, StateFlags::NONE);
        let time = self.clock.text();
        let date = self.config.frame.date.then(|| self.frame_date_text());
        let cap = p.text.metrics(&Painter::text_style(&time_style)).cap_height;
        let extra = if date.is_some() { FRAME_DATE_GAP } else { 0.0 };
        let time_baseline = match position {
            TopLeft | TopRight => FRAME_INK_TOP + cap,
            BottomLeft | BottomRight => FRAME_LAST_BASELINE - extra,
            // The ink of the block, from the top of the time to the last baseline, centered.
            Center => FRAME_CENTER_Y + (cap - extra) / 2.0,
        };
        let mut lines = vec![(time, time_baseline, time_style)];
        if let Some(date) = date {
            lines.push((date, time_baseline + FRAME_DATE_GAP, date_style));
        }
        lines
            .into_iter()
            .map(|(text, baseline, style)| {
                // Aligned by the ink, not by the advance (the side bearings would shift it).
                let width = p.measure(&text, &style);
                let (ink_left, ink_right) = p
                    .text
                    .ink_span(&text, &Painter::text_style(&style))
                    .unwrap_or((0.0, width));
                let x = match position {
                    TopLeft | BottomLeft => FRAME_LEFT - ink_left,
                    TopRight | BottomRight => FRAME_RIGHT - ink_right,
                    Center => FRAME_CENTER_X - (ink_left + ink_right) / 2.0,
                };
                (text, Rect::new(x, baseline, width, 0.0), style)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_frame_clock_is_on_the_ruler() {
        super::super::assert_on_ruler(&[
            ("FRAME_LEFT", FRAME_LEFT),
            ("FRAME_RIGHT", FRAME_RIGHT),
            ("FRAME_INK_TOP", FRAME_INK_TOP),
            ("FRAME_LAST_BASELINE", FRAME_LAST_BASELINE),
            ("FRAME_CENTER_X", FRAME_CENTER_X),
            ("FRAME_CENTER_Y", FRAME_CENTER_Y),
            ("FRAME_DATE_GAP", FRAME_DATE_GAP),
        ]);
    }
}
