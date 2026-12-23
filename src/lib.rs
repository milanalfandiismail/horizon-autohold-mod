mod state;

use std::sync::Mutex;

use mod_api::{
    ClientHost, ClientTickPostEvent, Corner, Hooks, KeyConflictContext, KeyRegistration,
    Registrar, RegistrationContext, RenderGuiPostEvent, SettingSpec,
};
pub use state::Mode;
use state::{Action, AutoHoldState};

pub const ID: &str = "auto_hold";
pub const KEY: &str = "toggle";
pub const DEFAULT_KEY: &str = "key.keyboard.g";
pub const ATTACK: &str = "key.attack";
pub const USE: &str = "key.use";
pub const INTERVAL_SETTING: &str = "right_click_ms";
pub const RIGHT_CLICK_MIN: f64 = 100.0;
pub const RIGHT_CLICK_MAX: f64 = 2000.0;
pub const RIGHT_CLICK_STEP: f64 = 50.0;
pub const RIGHT_CLICK_DEFAULT: f64 = 500.0;
pub const KEY_LABEL: &str = "key.auto_hold.toggle";
pub const INTERVAL_LABEL: &str = "auto_hold.setting.right_click_ms";
pub const INTERVAL_TOOLTIP: &str = "auto_hold.setting.right_click_ms.tooltip";
pub const CORNER: Corner = Corner::TopLeft;
pub const BACKGROUND: u32 = 0x7800_0000;
pub const INK_ON: u32 = 0x5555_FFFF;
pub const INK_OFF: u32 = 0xFFFF_FFFF;
pub const HEIGHT: f32 = 12.0;
pub const PADDING: f32 = 2.0;

pub fn right_click_interval_ms(value: Option<f64>) -> u64 {
    match value {
        Some(value) if value.is_finite() => {
            value.clamp(RIGHT_CLICK_MIN, RIGHT_CLICK_MAX).round() as u64
        }
        _ => RIGHT_CLICK_DEFAULT as u64,
    }
}

pub fn right_click_setting() -> SettingSpec {
    SettingSpec::range(
        INTERVAL_SETTING,
        INTERVAL_LABEL,
        RIGHT_CLICK_MIN,
        RIGHT_CLICK_MAX,
        RIGHT_CLICK_STEP,
        RIGHT_CLICK_DEFAULT,
    )
    .tooltip(INTERVAL_TOOLTIP)
}

pub fn status_text(mode: Mode, interval_ms: u64) -> String {
    match mode {
        Mode::Off => "Auto Hold: OFF".to_owned(),
        Mode::Left => "Auto Hold: LEFT".to_owned(),
        Mode::Right => format!("Auto Hold: RIGHT {interval_ms}ms"),
    }
}

pub fn status_ink(mode: Mode) -> u32 {
    if mode.is_on() {
        INK_ON
    } else {
        INK_OFF
    }
}

pub fn indicator_size(width: f32) -> [f32; 2] {
    [width + PADDING * 2.0, HEIGHT]
}

#[derive(Default)]
struct AutoHold {
    state: Mutex<AutoHoldState>,
}

impl AutoHold {
    fn with_state<R>(&self, f: impl FnOnce(&mut AutoHoldState) -> R) -> R {
        let mut guard = self.state.lock().unwrap_or_else(|e| e.into_inner());
        f(&mut guard)
    }

    fn apply_left(&self, host: &mut dyn ClientHost) {
        if host.set_mapping_down(ATTACK, true).is_ok() {
            let _ = host.click_mapping(ATTACK);
        } else {
            self.with_state(|state| state.apply_failed());
        }
    }

    fn release_left(host: &mut dyn ClientHost) {
        let _ = host.set_mapping_down(ATTACK, false);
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
                .label(KEY_LABEL)
                .context(KeyConflictContext::InGame),
        );
        let _ = r.register_setting(right_click_setting());
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        let key_down = host.is_down(ID, KEY);
        let playing = host.playing();
        let _ = host.consume_click(ID, KEY);
        let now_ms = host.millis();
        let interval_ms = right_click_interval_ms(host.setting_f64(INTERVAL_SETTING));
        let action = self.with_state(|state| state.step(key_down, playing, now_ms, interval_ms));
        match action {
            Action::None => {}
            Action::ApplyLeft => self.apply_left(host),
            Action::ReleaseLeft => Self::release_left(host),
            Action::ClickRight => {
                let _ = host.click_mapping(USE);
            }
        }
    }

    fn render_gui_post(&self, host: &dyn ClientHost, event: &mut RenderGuiPostEvent<'_>) {
        if !host.on(ID) || !host.playing() || !host.native_corner_shown(CORNER) {
            return;
        }
        let interval_ms = right_click_interval_ms(host.setting_f64(INTERVAL_SETTING));
        let mode = self.with_state(|state| state.mode());
        let text = status_text(mode, interval_ms);
        let draw = &mut *event.draw;
        let [w, h] = indicator_size(draw.text_width(&text));
        let (x, y) = event.corners.place(CORNER, w, h);
        draw.fill([x, y, w, h], BACKGROUND);
        draw.text(&text, [x + PADDING, y + PADDING], status_ink(mode), true);
    }
}

#[cfg(test)]
mod tests;
