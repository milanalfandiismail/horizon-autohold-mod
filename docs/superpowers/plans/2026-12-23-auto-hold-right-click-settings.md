# Auto Hold Right-Click Mode & Interval Setting Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add `LEFT`/`RIGHT` modes to Auto Hold, driven by the existing `G` hotkey, and expose the right-click spam interval as a live range setting in Options → Mods.

**Architecture:** Keep all timing and mode transitions in a pure `AutoHoldState` in `src/state.rs`. `src/lib.rs` reads input, the game clock, and the `right_click_ms` setting each tick, translates pure `Action`s into `click_mapping` / `set_mapping_down`, draws the HUD, and registers the range setting. Translations live in the existing asset JSON.

**Tech Stack:** Rust 2024, Horizon WASM client mod (`horizon-mod-api` pinned `c666da0ce8ba97d5542e9d321d40f9df10455e29`), `cargo-horizon-mod`, `cargo test --offline`.

**Spec:** `docs/superpowers/specs/2026-12-23-auto-hold-right-click-settings.md`

**Global Constraints:**
- Client-only WASM mod; no new crate dependencies.
- Do not hold the state mutex across any `host.*` call.
- Use `host.millis()` for timing; only differences are meaningful.
- Setting `right_click_ms`: range `100..=2000`, step `50`, default `500`; read live every tick/HUD frame.
- Default key remains `G` (`key.keyboard.g`), mapping ids remain `auto_hold` / `toggle`.
- Keep the existing Toggle Attack release workaround for `key.attack`.
- Every task ends with passing `cargo test --offline` and a commit.

**Review Focus (top five uncovered inputs/failure modes):**
1. Double-click window boundaries and key-edge handling (press at exactly 300 ms, held key, auto-repeat) — state tests in Task 2.
2. `playing == false` / screen open must stop clicks, cancel pending `LEFT`, release held attack, and resume cleanly — state tests in Task 2.
3. `LEFT` hold lifecycle across Apply failure, OFF, and LEFT↔RIGHT switching must never leave `key.attack` stuck — state tests in Task 2 and hook wiring review.
4. `RIGHT` cadence must not click early/extra, must handle live setting changes and backwards clock jumps — tests in Tasks 2 and 3.
5. Setting registration/translation key mismatch or invalid range — tests in Task 3 plus `cargo horizon-mod build --wasm`.

---

## File structure

- `src/state.rs` — pure mode/timer state machine and unit tests.
- `src/lib.rs` — constants, setting spec/helpers, HUD text, hook wiring, unit tests.
- `assets/auto_hold/lang/en_us.json` — translation entries for setting label/tooltip and keybind.
- `horizon-mod.toml`, `Cargo.toml`, `README.md` — release metadata and user documentation.
- `docs/superpowers/specs/2026-12-23-auto-hold-right-click-settings.md` — design reference (already written).

---

## Task 1: Fix the stale manifest test baseline

**Files:**
- Modify: `src/lib.rs`

**Interfaces:**
- Consumes: current WASM manifest `horizon-mod.toml` (`id`, `side`, `api`, `[wasm]`).
- Produces: green baseline test suite before feature work.

- [ ] **Step 1: Update the manifest test to match the WASM package**

In `src/lib.rs`, replace `manifest_pins_client_native_mod` with:

```rust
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
```

- [ ] **Step 2: Run the baseline test suite**

Run: `cargo test --offline`

Expected: 10 passed, 0 failed (previously 9 passed, 1 failed on `missing game = "26.3"`).

- [ ] **Step 3: Commit**

```sh
git add src/lib.rs
git commit -m "test: align Auto Hold manifest assertion with WASM package"
```

---

## Task 2: Implement OFF/LEFT/RIGHT modes, HUD, and live setting (vertical slice)

**Files:**
- Modify: `src/state.rs`
- Modify: `src/lib.rs`
- Modify: `assets/auto_hold/lang/en_us.json`

**Interfaces:**
- Consumes: `key_down`, `playing`, `now_ms` from `host.millis()`, and `host.setting_f64("right_click_ms")`.
- Produces:
  - `pub const DOUBLE_CLICK_MS: u64 = 300;`
  - `pub enum Mode { Off, Left, Right }` with `pub fn is_on(self) -> bool`
  - `pub enum Action { None, ApplyLeft, ReleaseLeft, ClickRight }`
  - `AutoHoldState` with `pub fn mode(&self) -> Mode`, `pub fn step(&mut self, key_down: bool, playing: bool, now_ms: u64, right_click_ms: u64) -> Action`, `pub fn apply_failed(&mut self)`
  - `pub const USE: &str = "key.use";`
  - `pub const INTERVAL_SETTING: &str = "right_click_ms";`
  - `pub const RIGHT_CLICK_MIN: f64 = 100.0;`
  - `pub const RIGHT_CLICK_MAX: f64 = 2000.0;`
  - `pub const RIGHT_CLICK_STEP: f64 = 50.0;`
  - `pub const RIGHT_CLICK_DEFAULT: f64 = 500.0;`
  - `pub fn right_click_interval_ms(value: Option<f64>) -> u64`
  - `pub fn right_click_setting() -> SettingSpec`
  - `pub fn status_text(mode: Mode, interval_ms: u64) -> String`
  - `pub fn status_ink(mode: Mode) -> u32`

- [ ] **Step 1: Write failing state-machine tests in `src/state.rs`**

Replace the tests in `src/state.rs` with:

```rust
#[test]
fn starts_off_and_idle() {
    let mut s = AutoHoldState::default();
    assert_eq!(s.mode(), Mode::Off);
    assert_eq!(s.step(false, true, 0, 500), Action::None);
}

#[test]
fn off_single_press_becomes_left_after_300ms() {
    let mut s = AutoHoldState::default();
    assert_eq!(s.step(true, true, 0, 500), Action::None);
    assert_eq!(s.step(false, true, 100, 500), Action::None);
    assert_eq!(s.step(false, true, 300, 500), Action::None); // boundary still waits
    assert_eq!(s.step(false, true, 301, 500), Action::ApplyLeft);
    assert_eq!(s.mode(), Mode::Left);
}

#[test]
fn off_double_press_enters_right_immediately() {
    let mut s = AutoHoldState::default();
    assert_eq!(s.step(true, true, 0, 500), Action::None);
    assert_eq!(s.step(false, true, 100, 500), Action::None);
    assert_eq!(s.step(true, true, 300, 500), Action::ClickRight); // inclusive boundary
    assert_eq!(s.mode(), Mode::Right);
}

#[test]
fn single_press_while_left_releases_immediately() {
    let mut s = AutoHoldState::default();
    s.step(true, true, 0, 500);
    assert_eq!(s.step(false, true, 400, 500), Action::ApplyLeft);
    assert_eq!(s.step(true, true, 500, 500), Action::ReleaseLeft);
    assert_eq!(s.mode(), Mode::Off);
    assert_eq!(s.step(false, true, 600, 500), Action::None);
}

#[test]
fn right_repeats_on_interval_and_not_early() {
    let mut s = AutoHoldState::default();
    assert_eq!(s.step(true, true, 0, 500), Action::None);
    assert_eq!(s.step(false, true, 50, 500), Action::None);
    assert_eq!(s.step(true, true, 100, 500), Action::ClickRight); // double -> RIGHT
    assert_eq!(s.step(false, true, 599, 500), Action::None);
    assert_eq!(s.step(false, true, 600, 500), Action::ClickRight);
    assert_eq!(s.step(false, true, 1099, 500), Action::None);
    assert_eq!(s.step(false, true, 1100, 500), Action::ClickRight);
}

#[test]
fn live_interval_change_takes_effect_next_tick() {
    let mut s = AutoHoldState::default();
    s.step(true, true, 0, 500);
    s.step(false, true, 50, 500);
    assert_eq!(s.step(true, true, 100, 500), Action::ClickRight);
    // Interval shortened to 100ms: 100ms after the last click it is due again.
    assert_eq!(s.step(false, true, 200, 100), Action::ClickRight);
}

#[test]
fn double_press_from_left_switches_to_right() {
    let mut s = AutoHoldState::default();
    s.step(true, true, 0, 500);
    assert_eq!(s.step(false, true, 400, 500), Action::ApplyLeft);
    assert_eq!(s.step(true, true, 500, 500), Action::ReleaseLeft);
    assert_eq!(s.step(false, true, 600, 500), Action::None);
    assert_eq!(s.step(true, true, 700, 500), Action::ClickRight);
    assert_eq!(s.mode(), Mode::Right);
}

#[test]
fn double_press_from_right_switches_to_left() {
    let mut s = AutoHoldState::default();
    s.step(true, true, 0, 500);
    s.step(false, true, 50, 500);
    assert_eq!(s.step(true, true, 100, 500), Action::ClickRight);
    assert_eq!(s.step(false, true, 200, 500), Action::None);
    assert_eq!(s.step(true, true, 300, 500), Action::None); // single press stops RIGHT
    assert_eq!(s.step(false, true, 350, 500), Action::None);
    assert_eq!(s.step(true, true, 400, 500), Action::ApplyLeft); // within 300ms -> LEFT
    assert_eq!(s.mode(), Mode::Left);
}

#[test]
fn screen_open_stops_actions_and_cancels_pending_single() {
    let mut s = AutoHoldState::default();
    assert_eq!(s.step(true, true, 0, 500), Action::None);
    assert_eq!(s.step(true, false, 100, 500), Action::None);
    assert_eq!(s.step(false, true, 500, 500), Action::None);
    assert_eq!(s.mode(), Mode::Off);
}

#[test]
fn left_resumes_on_screen_close_and_retries_failed_apply() {
    let mut s = AutoHoldState::default();
    s.step(true, true, 0, 500);
    assert_eq!(s.step(false, true, 400, 500), Action::ApplyLeft);
    assert_eq!(s.step(false, false, 500, 500), Action::None);
    assert_eq!(s.step(false, true, 600, 500), Action::ApplyLeft);
    s.apply_failed();
    assert_eq!(s.step(false, true, 700, 500), Action::ApplyLeft);
}

#[test]
fn right_resumes_with_immediate_click_after_screen_close() {
    let mut s = AutoHoldState::default();
    s.step(true, true, 0, 500);
    s.step(false, true, 50, 500);
    assert_eq!(s.step(true, true, 100, 500), Action::ClickRight);
    assert_eq!(s.step(false, false, 200, 500), Action::None);
    assert_eq!(s.step(false, true, 1000, 500), Action::ClickRight);
    assert_eq!(s.step(false, true, 1500, 500), Action::ClickRight);
}

#[test]
fn clock_regression_does_not_lock_right_spam() {
    let mut s = AutoHoldState::default();
    s.step(true, true, 0, 500);
    s.step(false, true, 50, 500);
    s.step(true, true, 100, 500);
    assert_eq!(s.step(false, true, 1000, 500), Action::ClickRight);
    assert_eq!(s.step(false, true, 100, 500), Action::ClickRight);
    assert_eq!(s.step(false, true, 600, 500), Action::ClickRight);
}

#[test]
fn holding_key_does_not_repeat_mode_changes() {
    let mut s = AutoHoldState::default();
    s.step(true, true, 0, 500);
    assert_eq!(s.step(true, true, 500, 500), Action::ApplyLeft);
    assert_eq!(s.step(true, true, 600, 500), Action::None);
    assert_eq!(s.mode(), Mode::Left);
}
```

- [ ] **Step 2: Run the state tests and confirm failure**

Run: `cargo test --offline state::`

Expected: compile failure because the old state only has `enabled` / `Apply` / `Release`.

- [ ] **Step 3: Implement `src/state.rs`**

```rust
//! Pure state machine for Auto Hold's LEFT hold and RIGHT spam modes.

pub const DOUBLE_CLICK_MS: u64 = 300;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Off,
    Left,
    Right,
}

impl Mode {
    pub fn is_on(self) -> bool {
        !matches!(self, Mode::Off)
    }

    fn other(self) -> Mode {
        match self {
            Mode::Left => Mode::Right,
            Mode::Right => Mode::Left,
            Mode::Off => Mode::Off,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    None,
    ApplyLeft,
    ReleaseLeft,
    ClickRight,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct AutoHoldState {
    mode: Mode,
    applied: bool,
    key_down: bool,
    pending_left_since: Option<u64>,
    off_since: Option<(u64, Mode)>,
    last_right_click: Option<u64>,
}

impl AutoHoldState {
    pub fn mode(&self) -> Mode {
        self.mode
    }

    pub fn apply_failed(&mut self) {
        self.applied = false;
    }

    pub fn step(
        &mut self,
        key_down: bool,
        playing: bool,
        now_ms: u64,
        right_click_ms: u64,
    ) -> Action {
        let pressed = key_down && !self.key_down;
        self.key_down = key_down;

        if !playing {
            self.pending_left_since = None;
            self.off_since = None;
            self.last_right_click = None;
            self.applied = false;
            return Action::None;
        }

        if pressed {
            match self.mode {
                Mode::Off => {
                    if let Some((since, from)) = self.off_since.take() {
                        if now_ms.saturating_sub(since) <= DOUBLE_CLICK_MS && from != Mode::Off {
                            return self.start(from.other(), now_ms);
                        }
                    }
                    if let Some(since) = self.pending_left_since.take() {
                        if now_ms.saturating_sub(since) <= DOUBLE_CLICK_MS {
                            return self.start(Mode::Right, now_ms);
                        }
                    }
                    self.pending_left_since = Some(now_ms);
                    return Action::None;
                }
                Mode::Left | Mode::Right => {
                    let from = self.mode;
                    self.mode = Mode::Off;
                    self.applied = false;
                    self.off_since = Some((now_ms, from));
                    self.pending_left_since = None;
                    self.last_right_click = None;
                    return if from == Mode::Left {
                        Action::ReleaseLeft
                    } else {
                        Action::None
                    };
                }
            }
        }

        if self.mode == Mode::Off {
            if let Some(since) = self.pending_left_since {
                if now_ms.saturating_sub(since) > DOUBLE_CLICK_MS {
                    return self.start(Mode::Left, now_ms);
                }
            }
            if let Some((since, _)) = self.off_since {
                if now_ms.saturating_sub(since) > DOUBLE_CLICK_MS {
                    self.off_since = None;
                }
            }
            return Action::None;
        }

        match self.mode {
            Mode::Left => {
                if !self.applied {
                    self.applied = true;
                    Action::ApplyLeft
                } else {
                    Action::None
                }
            }
            Mode::Right => {
                let interval = right_click_ms.max(1);
                let due = match self.last_right_click {
                    None => true,
                    Some(last) if now_ms < last => true,
                    Some(last) => now_ms - last >= interval,
                };
                if due {
                    self.last_right_click = Some(now_ms);
                    Action::ClickRight
                } else {
                    Action::None
                }
            }
            Mode::Off => unreachable!(),
        }
    }

    fn start(&mut self, mode: Mode, now_ms: u64) -> Action {
        self.pending_left_since = None;
        self.off_since = None;
        self.applied = false;
        self.last_right_click = None;
        self.mode = mode;
        match mode {
            Mode::Off => Action::None,
            Mode::Left => {
                self.applied = true;
                Action::ApplyLeft
            }
            Mode::Right => {
                self.last_right_click = Some(now_ms);
                Action::ClickRight
            }
        }
    }
}
```

- [ ] **Step 4: Add failing lib helper/status tests and translations**

In `src/lib.rs`, replace the old status tests with:

```rust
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
```

Update `assets/auto_hold/lang/en_us.json`:

```json
{
  "key.auto_hold.toggle": "Toggle Auto Hold",
  "auto_hold.setting.right_click_ms": "Right Click Interval (ms)",
  "auto_hold.setting.right_click_ms.tooltip": "Delay between right-click clicks while Auto Hold RIGHT mode is active. Default: 500 ms."
}
```

Run `cargo test --offline` and confirm failure (old lib does not yet expose the helper API).

- [ ] **Step 5: Implement helpers, registration, hook wiring, and HUD in `src/lib.rs`**

Import `SettingSpec` (and `SettingValue` under tests) from `mod_api`; use
`pub use state::Mode;` and `use state::{Action, AutoHoldState};`. Add:

```rust
pub const USE: &str = "key.use";
pub const INTERVAL_SETTING: &str = "right_click_ms";
pub const RIGHT_CLICK_MIN: f64 = 100.0;
pub const RIGHT_CLICK_MAX: f64 = 2000.0;
pub const RIGHT_CLICK_STEP: f64 = 50.0;
pub const RIGHT_CLICK_DEFAULT: f64 = 500.0;
pub const KEY_LABEL: &str = "key.auto_hold.toggle";
pub const INTERVAL_LABEL: &str = "auto_hold.setting.right_click_ms";
pub const INTERVAL_TOOLTIP: &str = "auto_hold.setting.right_click_ms.tooltip";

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
    if mode.is_on() { INK_ON } else { INK_OFF }
}
```

In `AutoHold`:
- Rename `apply` to `apply_left`; keep the same body (hold `key.attack`, click
  once, call `state.apply_failed()` on failure).
- Rename `release` to `release_left`; keep the Toggle Attack workaround.
- In `register`, after key mapping registration:

```rust
let _ = r.register_setting(right_click_setting());
```

- In `client_tick_post`:

```rust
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
```

- In `render_gui_post`, after the `on/playing/corner` guard:

```rust
let interval_ms = right_click_interval_ms(host.setting_f64(INTERVAL_SETTING));
let mode = self.with_state(|state| state.mode());
let text = status_text(mode, interval_ms);
let draw = &mut *event.draw;
let [w, h] = indicator_size(draw.text_width(&text));
let (x, y) = event.corners.place(CORNER, w, h);
draw.fill([x, y, w, h], BACKGROUND);
draw.text(&text, [x + PADDING, y + PADDING], status_ink(mode), true);
```

- [ ] **Step 6: Run all unit tests**

Run: `cargo test --offline`

Expected: all tests pass (manifest, state, status, interval, setting, indicator).

- [ ] **Step 7: Build the WASM package**

Run: `cargo horizon-mod build --wasm`

Expected: success; output `target/horizon-mod/auto_hold.hmod`; `horizon-mod.toml`
may be updated with a new `[wasm]` `sha512`/`toolchain`.

- [ ] **Step 8: Commit**

```sh
git add src/state.rs src/lib.rs assets/auto_hold/lang/en_us.json horizon-mod.toml
git commit -m "feat: add right-click mode, HUD status, and live interval setting"
```

---

## Task 3: Bump release metadata and update README

**Files:**
- Modify: `Cargo.toml`
- Modify: `horizon-mod.toml`
- Modify: `README.md`

**Interfaces:**
- Consumes: finished feature and build command.
- Produces: version `0.3.0` package docs and manifest metadata.

- [ ] **Step 1: Bump version and description**

- `Cargo.toml`: `version = "0.3.0"`.
- `horizon-mod.toml`: `version = "0.3.0"` and description such as
  `Three-mode auto hold: OFF, LEFT click hold, and timed RIGHT use-click spam, with configurable interval.`
- Keep existing `id`, `api`, `side`, `capabilities`, and `[wasm]` fields.

- [ ] **Step 2: Update README**

Update `README.md` to document:
- Current version `0.3.0`.
- Controls table for OFF / LEFT / RIGHT (single press, double press within
  300 ms, active single = immediate OFF, active double switches modes).
- HUD examples: `Auto Hold: OFF`, `Auto Hold: LEFT`, `Auto Hold: RIGHT 500ms`.
- Settings: Options → Mods → Auto Hold → `Right Click Interval (ms)`, range
  100–2000 ms, step 50 ms, default 500 ms; changes apply live.
- RIGHT clicks `key.use` once per interval, starting immediately; screen open
  pauses and close resumes.
- Keybind remains G in Options → Controls → Key Binds.
- Build/install commands unchanged; remove the outdated “Doesn’t touch
  right-click/use” note.
- Toggle Attack note and screen behavior.

- [ ] **Step 3: Rebuild and verify tests**

Run:

```sh
cargo test --offline
cargo horizon-mod build --wasm
```

Expected: all tests pass; `.hmod` builds; `horizon-mod.toml` has the new
version, description, and matching wasm hash. Verify the built package includes
`assets/auto_hold/lang/en_us.json` (translation keys present) if the package is
an archive.

- [ ] **Step 4: Manual smoke test checklist**

Install `target/horizon-mod/auto_hold.hmod` into the client `horizon-mods/` folder,
enable `mod.auto_hold:true` in `horizon-mods.txt`, restart the client:
- [ ] `G` once from OFF → after ~300 ms, `LEFT` HUD appears and left-click holds.
- [ ] `G` once from LEFT → `OFF` immediately; attack releases.
- [ ] Double-tap `G` from OFF → `RIGHT 500ms` and immediate `key.use` click;
      clicks repeat about every 500 ms.
- [ ] While LEFT active, double-tap `G` → switches to RIGHT; while RIGHT active,
      double-tap → switches to LEFT.
- [ ] Open chat/inventory → actions stop; close → active mode resumes.
- [ ] Options → Mods → Auto Hold shows the slider 100–2000 (step 50, default
      500); change to 200 → HUD shows `RIGHT 200ms` and spam speeds up after
      re-entering world; setting persists across restart.
- [ ] With vanilla Toggle Attack enabled, single press from LEFT still stops
      attack.

- [ ] **Step 5: Commit**

```sh
git add Cargo.toml horizon-mod.toml README.md
git commit -m "docs: release Auto Hold 0.3.0"
```

---

## Final verification and handoff

- [ ] Run `cargo fmt --check`; if formatting differs run `cargo fmt` and include it.
- [ ] Run `cargo test --offline` one final time.
- [ ] Run `cargo horizon-mod build --wasm` one final time and confirm
      `target/horizon-mod/auto_hold.hmod`.
- [ ] Confirm `git status` is clean and no unrelated files are staged.
- [ ] Ask the user which execution approach they want (Subagent-Driven Development
      is recommended for this multi-task feature) and whether they want the
      built `.hmod` committed/pushed/tagged or installed to a server/client.
