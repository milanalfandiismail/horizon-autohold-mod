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

#[cfg(test)]
mod tests;
