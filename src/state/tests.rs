use super::*;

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
    assert_eq!(s.step(false, true, 300, 500), Action::None);
    assert_eq!(s.step(false, true, 301, 500), Action::ApplyLeft);
    assert_eq!(s.mode(), Mode::Left);
}

#[test]
fn off_double_press_enters_right_immediately() {
    let mut s = AutoHoldState::default();
    assert_eq!(s.step(true, true, 0, 500), Action::None);
    assert_eq!(s.step(false, true, 100, 500), Action::None);
    assert_eq!(s.step(true, true, 300, 500), Action::ClickRight);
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
    assert_eq!(s.step(true, true, 100, 500), Action::ClickRight);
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
    assert_eq!(s.step(true, true, 300, 500), Action::None);
    assert_eq!(s.step(false, true, 350, 500), Action::None);
    assert_eq!(s.step(true, true, 400, 500), Action::ApplyLeft);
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
