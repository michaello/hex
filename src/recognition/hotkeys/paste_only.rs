//! With Globe for dictation and Control+Globe for paste-only, Control
//! can select the output at the beginning of the same recording.
use super::{CaptureInstant, HotkeyAction, Hotkeys, InputEvent, PrintReply, Shortcut};
use crate::app_settings::{CONTROL_KEY_MASK, FUNCTION_KEY_MASK};
use std::time::Duration;

const SELECT_WINDOW: Duration = Duration::from_secs(1);

impl Hotkeys {
    fn globe_shortcuts(&self) -> bool {
        let trigger = self.dictation.binding();
        trigger.key_code.is_none()
            && trigger.exact_modifiers(FUNCTION_KEY_MASK)
            && self.paste_only.as_ref().is_some_and(|machine| {
                let chord = machine.binding();
                chord.key_code.is_none()
                    && chord.exact_modifiers(FUNCTION_KEY_MASK | CONTROL_KEY_MASK)
            })
    }

    // Only a real press arms the window, never an API or mouse start.
    pub(in crate::recognition) fn resolve_input_action(
        &mut self,
        shortcut: Shortcut,
        action: HotkeyAction,
        at: CaptureInstant,
    ) -> (bool, Option<PrintReply>) {
        let output = self.resolve_action(shortcut, action);
        if shortcut == Shortcut::Dictation
            && action == HotkeyAction::Start
            && self.globe_shortcuts()
            && let Some(active) = self.active.as_mut()
        {
            active.globe_press = Some(at);
        }
        output
    }

    pub(super) fn choose_paste_only(&mut self, event: InputEvent, at: CaptureInstant) -> bool {
        let InputEvent::Flags(flags) = event else {
            return false;
        };
        let Some(start) = self.active.as_ref().and_then(|a| a.globe_press) else {
            return false;
        };
        if !at
            .checked_duration_since(start)
            .is_some_and(|elapsed| elapsed <= SELECT_WINDOW)
            || !self.globe_shortcuts()
        {
            return false;
        }
        // After a tap, Control alone selects paste-only. Control+Globe
        // while locked remains a finishing press, even in the first second.
        let expected = if self.dictation.is_holding() {
            flags
        } else if self.dictation.is_locked() && flags & FUNCTION_KEY_MASK == 0 {
            flags | FUNCTION_KEY_MASK
        } else {
            return false;
        };
        if !self
            .paste_only
            .as_ref()
            .is_some_and(|m| m.binding().exact_modifiers(expected))
        {
            return false;
        }
        if let Some(active) = self.active.as_mut() {
            active.paste_only = true;
        }
        true
    }

    // Disarm Return as soon as the choice is made. Control may produce
    // no action, and a later stop can come from the HUD or a command.
    pub(in crate::recognition) fn process_input(
        &mut self,
        event: InputEvent,
        at: CaptureInstant,
        on_paste_only: impl FnOnce(),
    ) -> Vec<(Shortcut, HotkeyAction)> {
        let chosen = self.active.as_ref().is_some_and(|a| a.paste_only);
        let actions = self.process(event, at);
        if !chosen && self.active.as_ref().is_some_and(|a| a.paste_only) {
            on_paste_only();
        }
        actions
    }
}

#[cfg(test)]
mod tests {
    use super::super::finish_chord::tests::globe_keys;
    use super::*;
    use crate::app_settings::{CONTROL_KEY_MASK as CTRL, FUNCTION_KEY_MASK as FN, SHIFT_KEY_MASK};

    fn edge(
        keys: &mut Hotkeys,
        flags: u64,
        ms: u64,
        changes: &mut usize,
    ) -> Vec<(Shortcut, HotkeyAction)> {
        let at = CaptureInstant::ZERO + Duration::from_millis(ms);
        let actions = keys.process_input(InputEvent::Flags(flags), at, || *changes += 1);
        for &(shortcut, action) in &actions {
            keys.resolve_input_action(shortcut, action, at);
        }
        actions
    }

    #[test]
    fn control_during_the_first_second_opts_out_once_and_plain_globe_finishes() {
        for (when, flags, selects) in [
            (150, CTRL, true),
            (1100, CTRL, true),
            (1101, CTRL, false),
            (200, SHIFT_KEY_MASK, false),
        ] {
            let mut keys = globe_keys();
            let mut changes = 0;
            assert_eq!(
                edge(&mut keys, FN, 100, &mut changes),
                [(Shortcut::Dictation, HotkeyAction::Start)]
            );
            assert!(edge(&mut keys, 0, 140, &mut changes).is_empty());
            assert!(edge(&mut keys, flags, when, &mut changes).is_empty());
            assert!(edge(&mut keys, 0, when + 10, &mut changes).is_empty());
            assert!(keys.dictation.is_locked());
            assert_eq!(changes, usize::from(selects));
            assert_eq!(
                edge(&mut keys, FN, 2000, &mut changes),
                [(Shortcut::Dictation, HotkeyAction::Finish)]
            );
            assert!(edge(&mut keys, 0, 2010, &mut changes).is_empty());
            assert_eq!(
                edge(&mut keys, FN, 3000, &mut changes),
                [(Shortcut::Dictation, HotkeyAction::Start)]
            );
            assert!(!keys.active.as_ref().unwrap().paste_only);
        }
    }

    #[test]
    fn control_joining_held_globe_never_restarts_the_audio() {
        let mut keys = globe_keys();
        let mut changes = 0;
        edge(&mut keys, FN, 100, &mut changes);
        for (flags, ms) in [
            (FN | CTRL, 135),
            (FN, 150),
            (FN | CTRL, 180),
            (CTRL, 200),
            (0, 240),
        ] {
            assert!(edge(&mut keys, flags, ms, &mut changes).is_empty());
        }
        assert_eq!(changes, 1);
        assert!(keys.dictation.is_locked());
        assert_eq!(
            edge(&mut keys, FN, 1200, &mut changes),
            [(Shortcut::Dictation, HotkeyAction::Finish)]
        );
    }

    #[test]
    fn no_early_control_without_the_globe_paste_only_binding() {
        let mut keys = globe_keys();
        keys.paste_only = None;
        let mut changes = 0;
        for (flags, ms) in [(FN, 100), (0, 150), (CTRL, 250), (0, 300)] {
            edge(&mut keys, flags, ms, &mut changes);
        }
        assert_eq!(changes, 0);
        assert!(keys.dictation.is_locked());
    }
}
