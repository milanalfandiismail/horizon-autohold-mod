# Auto Hold Right-Click Mode & Interval Setting — Design

Date: 2026-12-23
Status: Approved for planning (implementation pending)

## Goal

Extend the Auto Hold WASM client mod from a single ON/OFF left-click hold into a
three-mode control driven by one keybind (`G` by default):

- `OFF`
- `LEFT` — hold `key.attack` and click once, same as current Auto Hold.
- `RIGHT` — click `key.use` once every configurable interval (right-click spam),
  without holding use.

The right-click interval must be configurable at runtime from
**Options → Mods → Auto Hold** and update live without restarting the game.

## User-visible behavior

| Current mode | Input | Result |
| --- | --- | --- |
| `OFF` | single press | after a 300 ms double-click window, enter `LEFT` |
| `OFF` | double press (second press within 300 ms) | enter `RIGHT` immediately on second press |
| `LEFT` or `RIGHT` | single press | stop active action and enter `OFF` immediately |
| `LEFT` | double press (second within 300 ms) | first press stops `LEFT`; second press enters `RIGHT` |
| `RIGHT` | double press (second within 300 ms) | first press stops `RIGHT`; second press enters `LEFT` |

- A fresh key edge only; holding the key or auto-repeat never repeats a mode change.
- Screen/overlay open (`host.playing() == false`): no host actions; active mode
  persists, pending single-press wait and double-click window are canceled.
  On close, `LEFT` reapplies hold + click, `RIGHT` clicks immediately and resumes
  the interval.
- `RIGHT` first click is immediate when entering/resuming the mode. Subsequent
  clicks happen when at least `interval_ms` has elapsed since the previous click.
- HUD strings:
  - `Auto Hold: OFF`
  - `Auto Hold: LEFT`
  - `Auto Hold: RIGHT 500ms` (shows the currently effective interval)
- Active modes use the existing blue `INK_ON`; `OFF` uses `INK_OFF`.
- Default key remains `G`, rebindable in Options → Controls → Key Binds.
- Existing Toggle Attack workaround for releasing `key.attack` is preserved.

## Settings UI

Register one client-side range setting from `Hooks::register` using
`Registrar::register_setting`:

- Key: `right_click_ms`
- Label translation key: `auto_hold.setting.right_click_ms`
- Tooltip translation key: `auto_hold.setting.right_click_ms.tooltip`
- Range: min `100`, max `2000`, step `50`, default `500`
- Translation entries live in `assets/auto_hold/lang/en_us.json` alongside the
  existing key label, so no runtime `set_translations` call is needed.
- The mod reads `host.setting_f64("right_click_ms")` on every client tick and
  HUD render. Never cache the value across ticks. Missing/non-finite values fall
  back to `500`; finite values are clamped to `100..=2000` and rounded to the
  nearest millisecond before use.

## State machine

Pure logic lives in `src/state.rs`:

- `Mode { Off, Left, Right }`
- `Action { None, ApplyLeft, ReleaseLeft, ClickRight }`
- `AutoHoldState::step(&mut self, key_down: bool, playing: bool, now_ms: u64, right_click_ms: u64) -> Action`
- `AutoHoldState::mode(&self) -> Mode`
- `AutoHoldState::apply_failed(&mut self)` clears the applied flag so `LEFT`
  retries on the next tick.

Timing uses `host.millis()` differences with saturating subtraction. The
double-click window is fixed at 300 ms (inclusive: elapsed ≤ 300 counts as a
double press; a pending single press becomes `LEFT` on the first tick with
elapsed > 300 ms). If the clock moves backwards, `RIGHT` treats the next tick as
due and re-anchors its timer instead of locking up.

Host calls happen only outside the state mutex. `apply_left` sets
`key.attack` down and clicks it; `release_left` releases it with the existing
Toggle Attack workaround; `ClickRight` calls `click_mapping("key.use")`.

## Non-goals

- No separate hotkeys for LEFT/RIGHT; one G keybind only.
- No configurable double-click window in this version.
- No held right-click (each right action is a one-shot `click_mapping`).
- No new crate dependencies.
- No deployment to a live server as part of implementation; build and verify
  the `.hmod` locally.

## Acceptance criteria

1. `cargo test --offline` passes (including the previously stale manifest test).
2. `cargo horizon-mod build --wasm` succeeds and produces
   `target/horizon-mod/auto_hold.hmod`.
3. Unit tests cover every transition in the table, the 300 ms boundary, RIGHT
   interval cadence, live interval changes, screen pause/resume, failed-left
   retry, clock regression, and interval fallback/clamping.
4. The mod appears in Options → Mods with a working 100–2000 ms slider, and the
   HUD's `RIGHT <ms>ms` label follows the setting.
5. README and manifest describe the new controls, settings, and version.
