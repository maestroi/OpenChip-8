//! XO-CHIP audio: the 16-byte pattern buffer, the pitch register and the
//! playback position (XO-ChipSpecification.md "Audio": the buffer is treated
//! as a series of 1-bit samples controlling the buzzer noise).

/// The buzzer: a 16-byte pattern buffer (128 one-bit samples, MSB first)
/// played at `4000*2^((pitch-64)/48)` Hz while the sound timer is above
/// zero, looping; the playback position resets only when the timer reaches 0
/// or is set to 0 — not by `buzzer := vx` (spec, "Audio").
#[derive(Debug, Clone)]
pub struct Audio {
    /// Pattern buffer: Octo initialises it to zeroes, so without an explicit
    /// `audio` instruction no sound occurs (spec).
    pub pattern: [u8; 16],
    /// Pitch register (the vx of `pitch := vx`); 64 = the 4000 Hz default.
    pub pitch: u8,
    /// Playback position: the bit index into the pattern buffer (0..128).
    pub pos: u16,
    /// Fractional samples owed to the pattern (the playback rate is not a
    /// multiple of 60); carries across frames so the tone stays in tune.
    accum: f64,
}

impl Default for Audio {
    fn default() -> Self {
        Audio {
            pattern: [0; 16],
            pitch: 64,
            pos: 0,
            accum: 0.0,
        }
    }
}

impl Audio {
    /// The playback rate in Hz: `4000*2^((pitch-64)/48)` (spec).
    pub fn playback_rate(&self) -> f64 {
        4000.0 * 2f64.powf((self.pitch as f64 - 64.0) / 48.0)
    }

    /// One 1-bit sample at the playback position, advancing it (the pattern
    /// loops every 128 samples). A lit bit sounds the positive full scale,
    /// a dark bit the negative one, so the waveform is a square wave whose
    /// zero crossings mark the pattern's edges.
    pub fn sample(&mut self) -> i16 {
        let bit = (self.pattern[(self.pos / 8) as usize] >> (7 - (self.pos % 8))) & 1;
        self.pos = (self.pos + 1) % 128;
        if bit != 0 {
            i16::MAX
        } else {
            i16::MIN
        }
    }

    /// Advance playback by one 60 Hz frame (the playback rate / 60 samples,
    /// fractional remainder carried), appending whole samples to `out`.
    pub fn pump(&mut self, out: &mut Vec<i16>) {
        self.accum += self.playback_rate() / 60.0;
        let n = self.accum.floor() as usize;
        self.accum -= n as f64;
        for _ in 0..n {
            out.push(self.sample());
        }
    }

    /// Reset the playback position (the buzzer timer reached 0 or was set
    /// to 0); the next `sample` starts the pattern from the top.
    pub fn reset(&mut self) {
        self.pos = 0;
        self.accum = 0.0;
    }
}
