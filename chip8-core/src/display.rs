//! Framebuffer: two bitplanes (XO-CHIP), 64x32 (lores) or 128x64 (hires),
//! sprite draw with wrap (CHIP-8) or clip.
//!
//! Plane semantics (XO-ChipSpecification.md "Bitplanes" + Octo's reference
//! emulator): the FN01 mask selects which planes clear/sprite/scroll act on
//! (bit 0 = plane 1, bit 1 = plane 2; plane 1 = 0xF101, plane 2 = 0xF201,
//! plane 3 = 0xF301); with both planes selected a sprite consumes 2N bytes —
//! the first N to plane 1, the next N to plane 2 — and the collision flag is
//! set when a pixel of EITHER plane toggles off.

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
    /// planes[0] = plane 1, planes[1] = plane 2.
    planes: [Vec<bool>; 2],
    /// FN01 mask: bit 0 = plane 1, bit 1 = plane 2 (default 1 = plane 1).
    plane: u8,
    resolution: Resolution,
}

impl Display {
    pub fn new(resolution: Resolution) -> Display {
        let n = resolution.width() * resolution.height();
        Display {
            planes: [vec![false; n], vec![false; n]],
            plane: 1,
            resolution,
        }
    }

    pub fn resolution(&self) -> Resolution {
        self.resolution
    }

    /// SUPER-CHIP 00FF/00FE: switch resolution; the framebuffers are
    /// reallocated (cleared) because pixels do not carry across dimensions.
    pub fn set_resolution(&mut self, resolution: Resolution) {
        if self.resolution != resolution {
            self.resolution = resolution;
            let n = resolution.width() * resolution.height();
            self.planes = [vec![false; n], vec![false; n]];
        }
    }

    pub fn width(&self) -> usize {
        self.resolution.width()
    }

    pub fn height(&self) -> usize {
        self.resolution.height()
    }

    /// The FN01 plane mask (bit 0 = plane 1, bit 1 = plane 2).
    pub fn plane(&self) -> u8 {
        self.plane
    }

    /// XO-CHIP FN01 (0x00F1 + n << 8, Octo: `plane = x & 3`): select which
    /// planes the drawing instructions act on.
    pub fn set_plane(&mut self, mask: u8) {
        self.plane = mask & 0x3;
    }

    /// Is `plane` (0 = plane 1, 1 = plane 2) selected by the FN01 mask?
    pub fn plane_selected(&self, plane: usize) -> bool {
        self.plane & (1 << plane) != 0
    }

    /// How many planes are selected (0..=2).
    pub fn selected_layers(&self) -> usize {
        (self.plane & 1).count_ones() as usize + ((self.plane >> 1) & 1) as usize
    }

    /// 00E0 clear: acts only on the selected planes (XO-ChipSpecification.md:
    /// "clear, sprite and the various scroll-instructions apply only to the
    /// selected drawing plane(s)").
    pub fn clear(&mut self) {
        for p in 0..2 {
            if self.plane_selected(p) {
                self.planes[p].iter_mut().for_each(|px| *px = false);
            }
        }
    }

    /// Plane 1 pixel (the historical single-plane view; backward compatible).
    pub fn get(&self, x: usize, y: usize) -> bool {
        self.get_plane(0, x, y)
    }

    /// `plane` pixel (0 = plane 1, 1 = plane 2); out of bounds = blank.
    pub fn get_plane(&self, plane: usize, x: usize, y: usize) -> bool {
        if plane < 2 && x < self.width() && y < self.height() {
            self.planes[plane][y * self.width() + x]
        } else {
            false
        }
    }

    /// Set one pixel on every selected plane. `wrap` (CHIP-8) wraps
    /// coordinates; `clip` drops out-of-bounds pixels.
    pub fn set(&mut self, x: usize, y: usize, on: bool, wrap: bool) {
        let (w, h) = (self.width(), self.height());
        let (x, y) = if wrap { (x % w, y % h) } else { (x, y) };
        if x < w && y < h {
            for p in 0..2 {
                if self.plane_selected(p) {
                    self.planes[p][y * w + x] = on;
                }
            }
        }
    }

    /// Draw an 8-wide sprite of `rows` rows from `data` at (x, y); returns
    /// collision (any pixel cleared). With several planes selected, `data`
    /// holds `rows` bytes per selected plane in plane order (plane 1's rows
    /// first, then plane 2's — Octo's sprite(): the per-plane loop reads
    /// `len` bytes each); VF is set when a pixel of EITHER plane toggles off.
    pub fn draw_sprite(&mut self, x: u16, y: u16, data: &[u8], rows: usize, wrap: bool) -> bool {
        let mut collision = false;
        let mut offset = 0;
        for p in 0..2 {
            if !self.plane_selected(p) {
                continue;
            }
            let end = (offset + rows).min(data.len());
            collision |= self.draw_sprite_plane(p, x, y, &data[offset..end], wrap);
            offset += rows;
        }
        collision
    }

    /// Draw an 8-wide sprite of `sprite` onto ONE plane; returns collision.
    /// DXYN XORs the sprite; VF = 1 when a set bit landed on a lit pixel
    /// (collision), per chip8-doc.md / XO-ChipSpecification.md.
    pub fn draw_sprite_plane(
        &mut self,
        plane: usize,
        x: u16,
        y: u16,
        sprite: &[u8],
        wrap: bool,
    ) -> bool {
        let mut collision = false;
        for (row, &byte) in sprite.iter().enumerate() {
            for col in 0..8 {
                if byte & (0x80 >> col) == 0 {
                    continue;
                }
                let px = x as usize + col;
                let py = y as usize + row;
                let was_on = self.get_wrapped(plane, px, py, wrap);
                self.set_plane_bit(plane, px, py, !was_on, wrap);
                if was_on {
                    collision = true;
                }
            }
        }
        collision
    }

    fn get_wrapped(&self, plane: usize, x: usize, y: usize, wrap: bool) -> bool {
        if wrap {
            self.get_plane(plane, x % self.width(), y % self.height())
        } else {
            self.get_plane(plane, x, y)
        }
    }

    fn set_plane_bit(&mut self, plane: usize, x: usize, y: usize, on: bool, wrap: bool) {
        let (w, h) = (self.width(), self.height());
        let (x, y) = if wrap { (x % w, y % h) } else { (x, y) };
        if x < w && y < h {
            self.planes[plane][y * w + x] = on;
        }
    }

    /// SUPER-CHIP 00CN: shift the whole screen down by n pixels, on the
    /// selected planes. Scrolls never wrap (SuperChip.md): the top n rows
    /// become blank and rows past the bottom edge are lost.
    pub fn scroll_down(&mut self, n: usize) {
        if n == 0 {
            return;
        }
        for p in 0..2 {
            if self.plane_selected(p) {
                let (w, h) = (self.width(), self.height());
                let mut next = vec![false; w * h];
                for y in 0..h {
                    let ty = y + n;
                    if ty < h {
                        for x in 0..w {
                            next[ty * w + x] = self.planes[p][y * w + x];
                        }
                    }
                }
                self.planes[p] = next;
            }
        }
    }

    /// XO-CHIP 00DN: shift the whole screen up by n pixels — the functional
    /// complement of `scroll_down` (XO-ChipSpecification.md: "scroll-up n
    /// (0x00DN) scroll the contents of the display up by 0-15 pixels").
    /// Same no-wrap rule, on the selected planes only.
    pub fn scroll_up(&mut self, n: usize) {
        if n == 0 {
            return;
        }
        for p in 0..2 {
            if self.plane_selected(p) {
                let (w, h) = (self.width(), self.height());
                let mut next = vec![false; w * h];
                for y in 0..h {
                    let ty = y + n;
                    if ty < h {
                        for x in 0..w {
                            next[y * w + x] = self.planes[p][ty * w + x];
                        }
                    }
                }
                self.planes[p] = next;
            }
        }
    }

    /// SUPER-CHIP 00FB: shift the whole screen right by n pixels, on the
    /// selected planes; the left n columns become blank and columns past the
    /// right edge are lost (scrolls never wrap).
    pub fn scroll_right(&mut self, n: usize) {
        if n == 0 {
            return;
        }
        for p in 0..2 {
            if self.plane_selected(p) {
                let (w, h) = (self.width(), self.height());
                let mut next = vec![false; w * h];
                for x in 0..w {
                    let tx = x + n;
                    if tx < w {
                        for y in 0..h {
                            next[y * w + tx] = self.planes[p][y * w + x];
                        }
                    }
                }
                self.planes[p] = next;
            }
        }
    }

    /// SUPER-CHIP 00FC: shift the whole screen left by n pixels, on the
    /// selected planes; the right n columns become blank and columns past the
    /// left edge are lost (scrolls never wrap).
    pub fn scroll_left(&mut self, n: usize) {
        if n == 0 {
            return;
        }
        for p in 0..2 {
            if self.plane_selected(p) {
                let (w, h) = (self.width(), self.height());
                let mut next = vec![false; w * h];
                for x in n..w {
                    for y in 0..h {
                        next[y * w + (x - n)] = self.planes[p][y * w + x];
                    }
                }
                self.planes[p] = next;
            }
        }
    }
}
