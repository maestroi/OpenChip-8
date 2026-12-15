//! The 16-key state: press/release tracking with ~150 ms auto-release (SSH safety).

pub const KEY_COUNT: usize = 16;
pub const AUTO_RELEASE_MS: u128 = 150;

#[derive(Debug, Default)]
pub struct Keys {
    pressed: [bool; KEY_COUNT],
    since_ms: [u128; KEY_COUNT],
}

impl Keys {
    pub fn new() -> Keys {
        Keys::default()
    }

    pub fn press(&mut self, index: usize, now_ms: u128) {
        if index < KEY_COUNT {
            self.pressed[index] = true;
            self.since_ms[index] = now_ms;
        }
    }

    pub fn release(&mut self, index: usize) {
        if index < KEY_COUNT {
            self.pressed[index] = false;
        }
    }

    pub fn is_pressed(&self, index: usize) -> bool {
        index < KEY_COUNT && self.pressed[index]
    }

    /// Release any key held longer than the auto-release window. Returns the state as [bool; 16].
    pub fn auto_release(&mut self, now_ms: u128) -> [bool; KEY_COUNT] {
        for i in 0..KEY_COUNT {
            if self.pressed[i] && now_ms.wrapping_sub(self.since_ms[i]) >= AUTO_RELEASE_MS {
                self.pressed[i] = false;
            }
        }
        self.pressed
    }
}
