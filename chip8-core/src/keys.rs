//! The 16-key state: press/release tracking with ~150 ms auto-release (SSH safety).

pub const KEY_COUNT: usize = 16;
pub const AUTO_RELEASE_MS: u128 = 150;

#[derive(Debug, Default)]
pub struct Keys {
    pressed: [bool; KEY_COUNT],
    since_ms: [u128; KEY_COUNT],
    /// Press waiting to be delivered. A key tapped while the ROM is not
    /// scanning the keypad (Chicken Scratch animates its title for ~253 frames
    /// and only polls key 6 from ~255) would be dropped by the time the ROM
    /// reads it, so the one-tap start never registers.
    pending: [bool; KEY_COUNT],
    /// A pending press whose key the ROM has read at least once (so the ROM
    /// has seen the pre-press "released" state its start machine requires);
    /// the next frame reports it pressed.
    armed: [bool; KEY_COUNT],
}

impl Keys {
    pub fn new() -> Keys {
        Keys::default()
    }

    pub fn press(&mut self, index: usize, now_ms: u128) {
        if index < KEY_COUNT {
            self.pressed[index] = true;
            self.since_ms[index] = now_ms;
            self.pending[index] = true;
            self.armed[index] = false;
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

    /// The frame state the emulator sees: physical presses (after the
    /// auto-release window) plus any armed press awaiting delivery.
    pub fn frame_state(&mut self, now_ms: u128) -> [bool; KEY_COUNT] {
        let mut state = self.auto_release(now_ms);
        for i in 0..KEY_COUNT {
            state[i] |= self.pending[i] && self.armed[i];
        }
        state
    }

    /// Feed back one frame of key-scan observations (bits from
    /// `Cpu::key_reads` / `Cpu::key_reads_pressed`) to advance the latch:
    /// the first read of a pending key (whatever its value) arms delivery —
    /// the ROM has now seen the key's released state — and the first read of
    /// it as pressed consumes the latch, so the key reads as released from
    /// the next frame. A pending press therefore reaches a ROM that only
    /// polls later (Chicken Scratch's title animates ~253 frames before its
    /// start state machine polls key 6) as the released → pressed → released
    /// edge its start machine requires, from a single tap.
    pub fn consume(&mut self, observed: u16, observed_pressed: u16) {
        for i in 0..KEY_COUNT {
            if !self.pending[i] {
                continue;
            }
            let bit = 1u16 << i;
            if observed_pressed & bit != 0 {
                self.pending[i] = false;
                self.armed[i] = false;
            } else if observed & bit != 0 {
                self.armed[i] = true;
            }
        }
    }
}
