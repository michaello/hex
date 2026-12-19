//! A locked dictation stops on the first down edge. Give a longer paste-only
//! chord time to complete before that edge can commit a normal send.

use super::{CaptureInstant, Hotkeys, InputEvent};
use crate::app_settings::RuntimeHotkey;
use crate::suppression::{InputMonitor, ObservedInputEvent};
use std::time::Duration;

const JOIN: Duration = Duration::from_millis(150);

#[derive(Default)]
pub(in crate::recognition) struct FinishChord {
    buffered: Option<ObservedInputEvent>,
    waiting: bool,
}

impl FinishChord {
    pub(in crate::recognition) fn next(
        &mut self,
        monitor: &InputMonitor,
        hotkeys: &Hotkeys,
    ) -> Option<ObservedInputEvent> {
        self.poll(monitor, hotkeys, CaptureInstant::now)
    }

    fn poll(
        &mut self,
        monitor: &InputMonitor,
        hotkeys: &Hotkeys,
        now: impl Fn() -> CaptureInstant,
    ) -> Option<ObservedInputEvent> {
        let first = self
            .buffered
            .take()
            .or_else(|| monitor.events.try_recv().ok())?;
        let chord = hotkeys.finish_chord(first.event);
        if std::mem::take(&mut self.waiting) && chord.is_none() {
            // A command or suspension ended the recording while waiting.
            // Never let the buffered stop start another recording.
            drop(monitor.acknowledge_after(first));
            return monitor.events.try_recv().ok();
        }
        let Some(chord) = chord else {
            return Some(first);
        };
        let deadline = first.capture_at + JOIN;
        // Look at the queued timestamp first, even when the listener woke late.
        // No sleeps: the normal listener loop keeps draining audio and controls.
        match monitor.events.try_recv() {
            Ok(next)
                if next.capture_at <= deadline
                    && matches!(next.event, InputEvent::Flags(flags) if chord.exact_modifiers(flags)) =>
            {
                drop(monitor.acknowledge_after(first));
                Some(next)
            }
            Ok(next) => {
                self.buffered = Some(next);
                Some(first)
            }
            Err(_) if now() < deadline => {
                self.buffered = Some(first);
                self.waiting = true;
                None
            }
            Err(_) => Some(first),
        }
    }
}

impl Hotkeys {
    fn finish_chord(&self, event: InputEvent) -> Option<RuntimeHotkey> {
        let InputEvent::Flags(flags) = event else {
            return None;
        };
        let trigger = self.dictation.binding();
        let chord = self.paste_only.as_ref()?.binding();
        (self.dictation.is_locked()
            && trigger.key_code.is_none()
            && !trigger.is_empty()
            && trigger.exact_modifiers(flags)
            && chord.key_code.is_none()
            && chord.covers_modifiers(flags)
            && !chord.exact_modifiers(flags))
        .then_some(chord)
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::app_settings::{
        CONTROL_KEY_MASK as CTRL, FUNCTION_KEY_MASK as FN, HotkeyModifiers, RuntimeHotkeys,
    };
    use crate::recognition::hotkeys::Shortcut;
    use crate::suppression::HotkeyAction;

    pub(in crate::recognition::hotkeys) fn globe_keys() -> Hotkeys {
        let mut hotkeys = super::super::tests::hotkeys();
        let globe = RuntimeHotkey {
            modifiers: HotkeyModifiers {
                function: true,
                ..Default::default()
            },
            key_code: None,
        };
        hotkeys.configure_with(
            RuntimeHotkeys {
                dictation: globe,
                paste_only: Some(RuntimeHotkey {
                    modifiers: HotkeyModifiers {
                        function: true,
                        ..HotkeyModifiers::control()
                    },
                    key_code: None,
                }),
                ..Default::default()
            },
            CaptureInstant::ZERO,
        );
        hotkeys.dictation.set_toggle(true);
        hotkeys
    }

    fn locked() -> Hotkeys {
        let mut hotkeys = globe_keys();
        assert!(hotkeys.dictation.lock());
        hotkeys.begin_capture(Shortcut::Dictation, false);
        hotkeys
    }

    #[test]
    fn simultaneous_globe_control_finishes_once_in_either_order() {
        for first in [FN, CTRL] {
            for lifted in [CTRL, FN] {
                let mut hotkeys = locked();
                let (monitor, send) = InputMonitor::for_shortcut_test();
                let mut chord = FinishChord::default();
                let at = |ms| CaptureInstant::ZERO + Duration::from_millis(ms);
                send(InputEvent::Flags(first), at(1000));
                if first == FN {
                    assert!(chord.poll(&monitor, &hotkeys, || at(1020)).is_none());
                    assert_eq!(monitor.pending_events().oldest(), Some(at(1000)));
                }
                send(InputEvent::Flags(FN | CTRL), at(1050));
                send(InputEvent::Flags(lifted), at(1100));
                send(InputEvent::Flags(0), at(1150));
                let mut actions = Vec::new();
                while let Some(edge) = chord.poll(&monitor, &hotkeys, || at(1500)) {
                    let _ack = monitor.acknowledge_after(edge);
                    for (key, action) in hotkeys.process(edge.event, edge.capture_at) {
                        actions.push((key, action, hotkeys.finishes_without_return(key, action)));
                        hotkeys.resolve_action(key, action);
                    }
                }
                assert_eq!(actions, [(Shortcut::Dictation, HotkeyAction::Finish, true)]);
                assert!(!hotkeys.any_recording());
                assert_eq!(monitor.pending_events().oldest(), None);
            }
        }
    }

    #[test]
    fn ordinary_globe_stop_keeps_its_original_time_on_release_or_timeout() {
        for released in [true, false] {
            let mut hotkeys = locked();
            let (monitor, send) = InputMonitor::for_shortcut_test();
            let mut chord = FinishChord::default();
            let start = CaptureInstant::ZERO + Duration::from_secs(1);
            send(InputEvent::Flags(FN), start);
            assert!(chord.poll(&monitor, &hotkeys, || start).is_none());
            if released {
                send(InputEvent::Flags(0), start + Duration::from_millis(30));
            }
            let stop = chord
                .poll(&monitor, &hotkeys, || {
                    if released { start } else { start + JOIN }
                })
                .unwrap();
            assert_eq!(stop.capture_at, start);
            let actions = hotkeys.process(stop.event, stop.capture_at);
            assert_eq!(actions, [(Shortcut::Dictation, HotkeyAction::Finish)]);
            assert!(!hotkeys.finishes_without_return(Shortcut::Dictation, HotkeyAction::Finish));
            drop(monitor.acknowledge_after(stop));
            if released {
                let up = chord.next(&monitor, &hotkeys).unwrap();
                assert!(hotkeys.process(up.event, up.capture_at).is_empty());
                drop(monitor.acknowledge_after(up));
            }
            assert_eq!(monitor.pending_events().oldest(), None);
        }
    }
}
