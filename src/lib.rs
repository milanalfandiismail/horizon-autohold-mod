//! Auto Hold: press the toggle key (G by default) to keep `key.attack` held down.
//!
//! Enabling holds left-click and clicks once so attacking/block breaking starts immediately.
//! Disabling releases only the mod's hold, leaving the player's own held mouse button alone.

mod state;

use std::sync::Mutex;

use mod_api::{
    ClientHost, ClientTickPostEvent, Corner, Hooks, KeyConflictContext, KeyRegistration,
    Registrar, RegistrationContext, RenderGuiPostEvent,
};
use state::{Action, AutoHoldState};

/// The mod's id.
pub const ID: &str = "auto_hold";
/// The key's id within the mod.
pub const KEY: &str = "toggle";
/// Default key: `key.keyboard.g` (G).
pub const DEFAULT_KEY: &str = "key.keyboard.g";
/// The vanilla mapping this mod holds.
pub const ATTACK: &str = "key.attack";
/// HUD placement.
pub const CORNER: Corner = Corner::TopLeft;
/// HUD colors.
pub const BACKGROUND: u32 = 0x7800_0000;
pub const INK_ON: u32 = 0x5555_FFFF;
pub const INK_OFF: u32 = 0xFFFF_FFFF;
/// HUD box height and text inset, in GUI pixels.
pub const HEIGHT: f32 = 12.0;
pub const PADDING: f32 = 2.0;

/// The text shown in the HUD indicator.
pub fn status_text(enabled: bool) -> &'static str {
    if enabled {
        "Auto Hold: ON"
    } else {
        "Auto Hold: OFF"
    }
}

/// The text color shown in the HUD indicator.
pub fn status_ink(enabled: bool) -> u32 {
    if enabled {
        INK_ON
    } else {
        INK_OFF
    }
}

/// The indicator box size for text `width` GUI pixels wide.
pub fn indicator_size(width: f32) -> [f32; 2] {
    [width + PADDING * 2.0, HEIGHT]
}

#[derive(Default)]
struct AutoHold {
    // Never held across a host call: a host call can fire another of this mod's hooks.
    state: Mutex<AutoHoldState>,
}

impl AutoHold {
    fn with_state<R>(&self, f: impl FnOnce(&mut AutoHoldState) -> R) -> R {
        let mut guard = self.state.lock().unwrap_or_else(|e| e.into_inner());
        f(&mut guard)
    }

    fn apply(&self, host: &mut dyn ClientHost) {
        if host.set_mapping_down(ATTACK, true).is_ok() {
            let _ = host.click_mapping(ATTACK);
        } else {
            self.with_state(|state| state.apply_failed());
        }
    }

    fn release(host: &mut dyn ClientHost) {
        let _ = host.set_mapping_down(ATTACK, false);

        // With vanilla Toggle Attack enabled, `set_mapping_down(false)` does nothing. If attack
        // is still held while the physical mouse button is up, flip the toggle off again so
        // disabling auto-hold actually stops it.
        let still_down = host
            .mapping(ATTACK)
            .ok()
            .flatten()
            .is_some_and(|mapping| mapping.down);
        if still_down && matches!(host.mapping_physical_down(ATTACK), Ok(Some(false))) {
            let _ = host.set_mapping_down(ATTACK, true);
        }
    }
}

#[mod_api::horizon_mod]
impl Hooks for AutoHold {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        r.register_key_mapping(
            KeyRegistration::new(KEY, DEFAULT_KEY)
                .label("key.auto_hold.toggle")
                .context(KeyConflictContext::InGame),
        );
    }

    // This hook runs while a world is loaded; `playing` also tells us when a screen is open.
    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        let key_down = host.is_down(ID, KEY);
        let playing = host.playing();
        let _ = host.consume_click(ID, KEY);

        let action = self.with_state(|state| state.step(key_down, playing));
        match action {
            Action::None => {}
            Action::Apply => self.apply(host),
            Action::Release => Self::release(host),
        }
    }

    fn render_gui_post(&self, host: &dyn ClientHost, event: &mut RenderGuiPostEvent<'_>) {
        if !host.on(ID) || !host.playing() || !host.native_corner_shown(CORNER) {
            return;
        }

        let enabled = self.with_state(|state| state.enabled());
        let text = status_text(enabled);
        let draw = &mut *event.draw;
        let [w, h] = indicator_size(draw.text_width(text));
        let (x, y) = event.corners.place(CORNER, w, h);
        draw.fill([x, y, w, h], BACKGROUND);
        draw.text(text, [x + PADDING, y + PADDING], status_ink(enabled), true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest_pins_client_native_mod() {
        let manifest = include_str!("../horizon-mod.toml");
        for expected in [
            "id = \"auto_hold\"",
            "side = \"client\"",
            "game = \"26.3\"",
            "horizon = \"c666da0ce8ba97d5542e9d321d40f9df10455e29\"",
            "mixins = \"4b21053b491513f3991272cca1898e39889de06c\"",
        ] {
            assert!(manifest.contains(expected), "missing {expected}");
        }
    }

    #[test]
    fn status_text_changes_with_toggle() {
        assert_eq!(status_text(true), "Auto Hold: ON");
        assert_eq!(status_text(false), "Auto Hold: OFF");
        assert_eq!(status_ink(true), INK_ON);
        assert_eq!(status_ink(false), INK_OFF);
    }

    #[test]
    fn indicator_box_pads_text_and_uses_fixed_height() {
        assert_eq!(indicator_size(80.0), [84.0, HEIGHT]);
    }
}
