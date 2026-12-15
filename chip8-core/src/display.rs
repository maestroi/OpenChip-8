//! Framebuffer: 64x32 (lores) or 128x64 (hires), sprite draw with wrap (CHIP-8) or clip.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Resolution {
    Lores,
    Hires,
}

impl Resolution {
    pub fn width(self) -> usize {
        match self {
            Resolution::Lores => 64,
            Resolution::Hires => 128,
        }
    }

    pub fn height(self) -> usize {
        match self {
            Resolution::Lores => 32,
            Resolution::Hires => 64,
        }
    }
}

pub struct Display {
    pixels: Vec<bool>,
    resolution: Resolution,
}

impl Display {
    pub fn new(resolution: Resolution) -> Display {
        Display {
            pixels: vec![false; resolution.width() * resolution.height()],
            resolution,
        }
    }

    pub fn resolution(&self) -> Resolution {
        self.resolution
    }

    /// SUPER-CHIP 00FF/00FE: switch resolution; the framebuffer is reallocated
    /// (cleared) because pixels do not carry across dimensions.
    pub fn set_resolution(&mut self, resolution: Resolution) {
        if self.resolution != resolution {
            self.resolution = resolution;
            self.pixels = vec![false; resolution.width() * resolution.height()];
        }
    }

    pub fn width(&self) -> usize {
        self.resolution.width()
    }

    pub fn height(&self) -> usize {
        self.resolution.height()
    }

    pub fn clear(&mut self) {
        self.pixels.iter_mut().for_each(|p| *p = false);
    }

    pub fn get(&self, x: usize, y: usize) -> bool {
        if x < self.width() && y < self.height() {
            self.pixels[y * self.width() + x]
        } else {
            false
        }
    }

    /// Set one pixel. `wrap` (CHIP-8) wraps coordinates; `clip` drops out-of-bounds pixels.
    pub fn set(&mut self, x: usize, y: usize, on: bool, wrap: bool) {
        let (w, h) = (self.width(), self.height());
        let (x, y) = if wrap { (x % w, y % h) } else { (x, y) };
        if x < w && y < h {
            self.pixels[y * w + x] = on;
        }
    }

    /// Draw an 8-wide sprite from `sprite` at (x, y); returns collision (any pixel cleared).
    pub fn draw_sprite(&mut self, x: u16, y: u16, sprite: &[u8], wrap: bool) -> bool {
        let mut collision = false;
        for (row, &byte) in sprite.iter().enumerate() {
            for col in 0..8 {
                if byte & (0x80 >> col) == 0 {
                    continue;
                }
                let px = x as usize + col;
                let py = y as usize + row;
                // DXYN XORs the sprite; VF = 1 when a set bit landed on a lit
                // pixel (collision), per chip8-doc.md.
                let was_on = self.get_wrapped(px, py, wrap);
                self.set(px, py, !was_on, wrap);
                if was_on {
                    collision = true;
                }
            }
        }
        collision
    }

    fn get_wrapped(&self, x: usize, y: usize, wrap: bool) -> bool {
        if wrap {
            self.get(x % self.width(), y % self.height())
        } else {
            self.get(x, y)
        }
    }

    /// SUPER-CHIP 00CN: shift the whole screen down by n pixels. Scrolls
    /// never wrap (SuperChip.md): the top n rows become blank and rows
    /// past the bottom edge are lost.
    pub fn scroll_down(&mut self, n: usize) {
        let (w, h) = (self.width(), self.height());
        if n == 0 {
            return;
        }
        let mut next = vec![false; w * h];
        for y in 0..h {
            let ty = y + n;
            if ty < h {
                for x in 0..w {
                    next[ty * w + x] = self.pixels[y * w + x];
                }
            }
        }
        self.pixels = next;
    }

    /// XO-CHIP 00DN: shift the whole screen up by n pixels — the functional
    /// complement of `scroll_down` (XO-ChipSpecification.md: "scroll-up n
    /// (0x00DN) scroll the contents of the display up by 0-15 pixels").
    /// Same no-wrap rule: the bottom n rows become blank and rows past the
    /// top edge are lost.
    pub fn scroll_up(&mut self, n: usize) {
        let (w, h) = (self.width(), self.height());
        if n == 0 {
            return;
        }
        let mut next = vec![false; w * h];
        for y in 0..h {
            let ty = y + n;
            if ty < h {
                for x in 0..w {
                    next[y * w + x] = self.pixels[ty * w + x];
                }
            }
        }
        self.pixels = next;
    }

    /// SUPER-CHIP 00FB: shift the whole screen right by n pixels; the
    /// left n columns become blank and columns past the right edge are
    /// lost (scrolls never wrap).
    pub fn scroll_right(&mut self, n: usize) {
        let (w, h) = (self.width(), self.height());
        if n == 0 {
            return;
        }
        let mut next = vec![false; w * h];
        for x in 0..w {
            let tx = x + n;
            if tx < w {
                for y in 0..h {
                    next[y * w + tx] = self.pixels[y * w + x];
                }
            }
        }
        self.pixels = next;
    }

    /// SUPER-CHIP 00FC: shift the whole screen left by n pixels; the
    /// right n columns become blank and columns past the left edge are
    /// lost (scrolls never wrap).
    pub fn scroll_left(&mut self, n: usize) {
        let (w, h) = (self.width(), self.height());
        if n == 0 {
            return;
        }
        let mut next = vec![false; w * h];
        for x in n..w {
            for y in 0..h {
                next[y * w + (x - n)] = self.pixels[y * w + x];
            }
        }
        self.pixels = next;
    }
}
