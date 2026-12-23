//! Pure state machine for toggling a held left-click.

/// The host action to perform after one client tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    None,
    /// Hold `key.attack` down, and click it once to start attacking/breaking.
    Apply,
    /// Let go of the mod's hold on `key.attack`.
    Release,
}

/// Tracks whether auto-hold is enabled and whether our hold is currently applied.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct AutoHoldState {
    enabled: bool,
    applied: bool,
    key_down: bool,
}

impl AutoHoldState {
    pub fn enabled(&self) -> bool {
        self.enabled
    }

    /// Advances the state by one client tick.
    ///
    /// `key_down` is the current state of the toggle key; only a fresh press toggles, so holding
    /// the key (and its auto-repeat) does not flip auto-hold every tick. `playing` is false while
    /// a screen or overlay is open: the game releases held mappings then, so a re-open reapplies
    /// the hold if auto-hold is still enabled.
    pub fn step(&mut self, key_down: bool, playing: bool) -> Action {
        let key_pressed = key_down && !self.key_down;
        self.key_down = key_down;

        if key_pressed && playing {
            self.enabled = !self.enabled;
        }

        if !playing {
            self.applied = false;
            return Action::None;
        }

        match (self.enabled, self.applied) {
            (true, false) => {
                self.applied = true;
                Action::Apply
            }
            (false, true) => {
                self.applied = false;
                Action::Release
            }
            _ => Action::None,
        }
    }

    /// The host refused to apply the hold (for example, no world was available after a race).
    /// Clear `applied` so the next tick retries while auto-hold is still enabled.
    pub fn apply_failed(&mut self) {
        self.applied = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_disabled_and_idle() {
        let mut state = AutoHoldState::default();
        assert!(!state.enabled);
        assert!(!state.applied);
        assert_eq!(state.step(false, true), Action::None);
    }

    #[test]
    fn fresh_press_enables_and_applies_once() {
        let mut state = AutoHoldState::default();

        assert_eq!(state.step(true, true), Action::Apply);
        assert!(state.enabled);
        assert!(state.applied);
        assert_eq!(state.step(true, true), Action::None);
        assert_eq!(state.step(false, true), Action::None);
        assert_eq!(state.step(false, true), Action::None);
    }

    #[test]
    fn second_fresh_press_disables_and_releases_once() {
        let mut state = AutoHoldState::default();

        assert_eq!(state.step(true, true), Action::Apply);
        assert_eq!(state.step(false, true), Action::None);
        assert_eq!(state.step(true, true), Action::Release);
        assert!(!state.enabled);
        assert!(!state.applied);
        assert_eq!(state.step(false, true), Action::None);
    }

    #[test]
    fn screen_close_reapplies_when_enabled() {
        let mut state = AutoHoldState::default();

        assert_eq!(state.step(true, true), Action::Apply);
        assert_eq!(state.step(false, false), Action::None);
        assert!(!state.applied);
        assert!(state.enabled);

        assert_eq!(state.step(false, true), Action::Apply);
        assert!(state.applied);
    }

    #[test]
    fn screen_open_resets_held_key_edge() {
        let mut state = AutoHoldState::default();

        assert_eq!(state.step(false, true), Action::None);
        assert_eq!(state.step(true, true), Action::Apply);
        // The key is released behind a screen, then pressed again after closing it.
        assert_eq!(state.step(false, false), Action::None);
        assert_eq!(state.step(true, true), Action::None);
        assert!(!state.enabled);
        assert!(!state.applied);
    }

    #[test]
    fn failed_apply_retries_next_tick() {
        let mut state = AutoHoldState::default();

        assert_eq!(state.step(true, true), Action::Apply);
        state.apply_failed();
        assert!(!state.applied);
        assert!(state.enabled);
        assert_eq!(state.step(false, true), Action::Apply);
    }

    #[test]
    fn toggling_while_not_playing_does_not_touch_host() {
        let mut state = AutoHoldState::default();

        assert_eq!(state.step(true, false), Action::None);
        assert!(!state.enabled);
        assert_eq!(state.step(false, false), Action::None);
    }
}
