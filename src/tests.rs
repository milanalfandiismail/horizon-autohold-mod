use super::*;
use mod_api::SettingValue;

#[test]
fn manifest_pins_wasm_client_mod() {
    let manifest = include_str!("../horizon-mod.toml");
    for expected in [
        "id = \"auto_hold\"",
        "side = \"client\"",
        "api = \"0.2\"",
        "[wasm]",
        "toolchain = \"1.99.1",
    ] {
        assert!(manifest.contains(expected), "missing {expected}");
    }
}

#[test]
fn status_text_shows_mode_and_interval() {
    assert_eq!(status_text(Mode::Off, 500), "Auto Hold: OFF");
    assert_eq!(status_text(Mode::Left, 500), "Auto Hold: LEFT");
    assert_eq!(status_text(Mode::Right, 500), "Auto Hold: RIGHT 500ms");
    assert_eq!(status_ink(Mode::Off), INK_OFF);
    assert_eq!(status_ink(Mode::Left), INK_ON);
    assert_eq!(status_ink(Mode::Right), INK_ON);
}

#[test]
fn interval_setting_falls_back_and_clamps() {
    assert_eq!(right_click_interval_ms(None), 500);
    assert_eq!(right_click_interval_ms(Some(f64::NAN)), 500);
    assert_eq!(right_click_interval_ms(Some(50.0)), 100);
    assert_eq!(right_click_interval_ms(Some(2500.0)), 2000);
    assert_eq!(right_click_interval_ms(Some(750.0)), 750);
}

#[test]
fn right_click_setting_is_a_valid_range() {
    let setting = right_click_setting();
    assert_eq!(setting.key, INTERVAL_SETTING);
    assert_eq!(setting.label, "auto_hold.setting.right_click_ms");
    assert_eq!(
        setting.tooltip.as_deref(),
        Some("auto_hold.setting.right_click_ms.tooltip")
    );
    assert_eq!(setting.check(), Ok(()));
    assert!(matches!(setting.default_value(), SettingValue::Range(v) if v == 500.0));
}

#[test]
fn indicator_box_pads_text_and_uses_fixed_height() {
    assert_eq!(indicator_size(80.0), [84.0, HEIGHT]);
}
