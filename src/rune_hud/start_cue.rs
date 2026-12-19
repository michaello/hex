//! One visual acknowledgement of the first audio in a recording. The
//! shortcut can precede a cold microphone by much more than half a second.
use super::{DotFrame, Hud, HudEvent, IndicatorPosition, Layout, WINDOW, hover_lock::Controls};
use std::time::{Duration, Instant};

const DURATION: Duration = Duration::from_millis(500);
const MARGIN: f32 = 8.0;
const PEAK_SCALE: f32 = 3.0;

#[derive(Default)]
pub(super) enum Cue {
    #[default]
    Off,
    WaitingForAudio,
    Ready,
    Playing {
        last: Instant,
        elapsed: Duration,
    },
}

impl Cue {
    pub(super) fn observe(&mut self, event: &HudEvent) {
        match event {
            HudEvent::Started => {
                *self = if crate::labs::hud_start_cue() && !crate::labs::classic_indicator() {
                    Self::WaitingForAudio
                } else {
                    Self::Off
                };
            }
            HudEvent::Meter { .. } if matches!(self, Self::WaitingForAudio) => *self = Self::Ready,
            HudEvent::Submitted { .. }
            | HudEvent::Discarded
            | HudEvent::Cancelled
            | HudEvent::Failed { .. }
            | HudEvent::Reset => *self = Self::Off,
            _ => {}
        }
    }

    fn strength(&mut self, now: Instant) -> f32 {
        // Start on the first drawn frame so a cold GPU cannot eat the cue.
        if matches!(self, Self::Ready) {
            *self = Self::Playing {
                last: now,
                elapsed: Duration::ZERO,
            };
        }
        let Self::Playing { last, elapsed } = self else {
            return 0.0;
        };
        // Bound long frame gaps so a stalled first draw cannot skip the peak.
        *elapsed += now
            .saturating_duration_since(*last)
            .min(Duration::from_millis(50));
        *last = now;
        if *elapsed >= DURATION {
            *self = Self::Off;
            return 0.0;
        }
        let seconds = elapsed.as_secs_f32();
        // Grow quickly, pause at full size, then ease back to rest.
        let rise = 1.0 - (1.0 - seconds / 0.14).max(0.0).powi(3);
        let t = ((seconds - 0.20) / 0.30).clamp(0.0, 1.0);
        rise * (1.0 - t * t * (3.0 - 2.0 * t))
    }
}

impl Hud {
    pub(super) fn step_waveform(&mut self, now: Instant, dt: f32, controls: Controls) {
        if !self.model.active() {
            return;
        }
        let strength = self.cue.strength(now);
        let mut frame =
            self.model
                .step_with_start(now, dt, self.reduce, controls.glass || strength > 0.0);
        if strength > 0.0 && self.layout.island.is_none() {
            frame.start_glow = strength;
            if !self.reduce
                && !self.layout.anchor_left
                && self.layout.fit >= 1.0
                && frame.tuning.placement == super::dot_scope::Placement::Below
            {
                enlarge(
                    &mut frame,
                    self.layout,
                    self.position,
                    controls.extension(self.hover.progress()),
                );
            }
        }
        self.drawn = Some(frame);
    }
}

// Transform the shared frame so the shader, clipboard and hover hit targets
// agree. Keep the edge nearest the menu bar or Dock fixed during the zoom.
fn enlarge(frame: &mut DotFrame, layout: Layout, position: IndicatorPosition, extra: f32) {
    let pose = &mut frame.pose;
    let amount = frame.start_glow;
    pose.width += (frame.tuning.width - pose.width) * amount;
    let half = pose.width * 0.5;
    let x = WINDOW.0 * 0.5 + layout.center[0];
    let y = WINDOW.1 * 0.5 + layout.center[1];
    let bottom = position == IndicatorPosition::Bottom;
    let room = if bottom { y } else { WINDOW.1 - y };
    let limit = ((x - MARGIN) / half)
        .min((WINDOW.0 - x - MARGIN) / (half + extra))
        .min(0.5 + (room - MARGIN) / pose.height)
        .min(PEAK_SCALE)
        .max(1.0);
    pose.scale = (pose.scale + (PEAK_SCALE - pose.scale) * amount).min(limit);
    let offset = (pose.scale - 1.0).max(0.0) * pose.height * 0.5;
    frame.start_offset = if bottom { -offset } else { offset };
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rune_hud::{
        DotUniforms, IndicatorModel, Target, dot_scope::Tuning, hover_lock::WingGeom,
    };

    #[test]
    fn full_cue_fits_with_the_paste_only_badge() {
        let mut frame = IndicatorModel::new(Tuning::default(), Instant::now()).frame();
        frame.start_glow = 1.0;
        let controls = Controls {
            paste_only: true,
            ..Default::default()
        };
        let layout = Layout::default();
        enlarge(
            &mut frame,
            layout,
            IndicatorPosition::Top,
            controls.extension(0.0),
        );
        let [x, y, w, h] = WingGeom::compute(&frame, layout, controls, 0.0, false).pill_rect;
        assert_eq!(frame.pose.scale, 3.0);
        assert!(x >= MARGIN && x + w <= WINDOW.0 - MARGIN);
        assert!(y >= MARGIN && y + h <= WINDOW.1 - MARGIN);
    }

    #[test]
    fn cue_keeps_hover_buttons_aligned() {
        let mut frame = IndicatorModel::new(Tuning::default(), Instant::now()).frame();
        frame.start_glow = 1.0;
        let controls = Controls {
            glass: true,
            cancel: true,
            paste_only: true,
        };
        let layout = Layout::default();

        let extra = controls.extension(1.0);
        enlarge(&mut frame, layout, IndicatorPosition::Bottom, extra);
        let geom = WingGeom::compute(&frame, layout, controls, 1.0, true);
        let uniforms =
            DotUniforms::new_with_hud(&frame, layout, Target::whole((640, 256), 2.0), true, extra);
        let [x, y, w, h] = geom.pill_rect;
        assert!(x + w <= WINDOW.0 - MARGIN + 0.001);
        assert!((y + h * 0.5 - WINDOW.1 * 0.5 - uniforms.plate_layout[1]).abs() < 0.001);
        assert_eq!(uniforms.wing[2], 1.0);
    }

    #[test]
    fn a_stalled_first_draw_does_not_skip_the_pulse() {
        let mut cue = Cue::Ready;
        let start = Instant::now();
        assert_eq!(cue.strength(start), 0.0);
        assert!(cue.strength(start + Duration::from_secs(1)) > 0.5);
        assert!(cue.strength(start + Duration::from_millis(1050)) > 0.9);
        assert_eq!(cue.strength(start + Duration::from_millis(1100)), 1.0);
    }
}
