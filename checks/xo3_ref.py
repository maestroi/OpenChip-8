#!/usr/bin/env python3
"""checks/xo3_ref.py — independent reference screens for the 8-scrolling test.

Runs the ROM's own test routines (roms/8-scrolling.ch8, loaded at 0x200)
instruction-by-instruction from a blank screen, using ONLY documented
semantics — no chip8-core code is involved:

  * CHIP-8: DXYN sprite XOR draw (wrapping), CLS, jumps, register ops.
  * SUPER-CHIP (SuperChip.md): 00CN scroll-down n, 00FB scroll-right 4,
    00FC scroll-left 4 — "Scroll instructions do not wrap ... leaves blank
    pixels"; 00FF hires / 00FE lores (a mode switch blanks the screen; the
    routines CLS first either way).
  * XO-CHIP (XO-ChipSpecification.md): 00DN scroll-up n, the no-wrap
    complement of 00CN. Plane 1 only (the routines never select planes).

Routine ranges (from a linear disassembly of the ROM; stop at WAITKEY):
  schip-lores    0x3ca..0x47e  (scrolling-superchip-lores-full-pixels +
                 the shared scrolling-draw-borders-lores at 0x43a)
  xochip-lores   0x502..0x562  (scrolling-xochip-lores)
  xochip-hires   0x56a..0x5ce  (scrolling-xochip-hires)

Why it exists: checks/expected/lores-scrolling.png and hires-scrolling.png
are the suite's SUPER-CHIP pass screens (the README labels the lores one
"Result of the scrolling test for `lores` SUPER-CHIP"), so they cannot gate
the XO-CHIP runs. This simulator is validated by reproducing the suite's
published lores-scrolling.png at 0 differing pixels (the schip-lores leg);
the same validated semantics then produce the XO-CHIP pass screens
(xo3-ref-*.png) that checks/xo3.sh compares against.

CLI:  python3 checks/xo3_ref.py <routine> --screenshot out.ppm [--png out.png
      --scale N]     (png: suite palette #996600 bg / #FFCC00 fg, RGBA)
"""
import struct
import sys
import zlib

BASE = 0x200  # the ROM loads at 0x200 (chip8-cli convention for this ROM)

ROUTINES = {
    # name: (start pc, stop pc [WAITKEY], width, height)
    "schip-lores": (0x3CA, 0x480, 64, 32),
    "xochip-lores": (0x502, 0x564, 64, 32),
    "xochip-hires": (0x56A, 0x5D0, 128, 64),
}


class Machine:
    def __init__(self, rom, w, h):
        self.mem = bytearray(65536)
        self.mem[BASE:BASE + len(rom)] = rom
        self.v = [0] * 16
        self.i = 0
        self.pc = 0
        self.stack = []
        self.set_res(w, h)

    def set_res(self, w, h):
        self.w, self.h = w, h
        self.rows = [0] * h  # bitmask, bit (w-1-x) = column x

    def clear(self):
        self.rows = [0] * self.h

    def scroll_down(self, n):
        self.rows = ([0] * n + self.rows[:self.h - n])[:self.h]

    def scroll_up(self, n):
        self.rows = (self.rows[n:] + [0] * n)[:self.h]

    def scroll_right(self, n):  # SuperChip.md: right 4, blank left edge
        # column 0 is the MSB, so a right-shift moves content right
        m = (1 << self.w) - 1
        self.rows = [((r >> n) & m) for r in self.rows]

    def scroll_left(self, n):  # SuperChip.md: left 4, blank right edge
        m = (1 << self.w) - 1
        self.rows = [((r << n) & m) for r in self.rows]

    def sprite(self, x, y, n):
        for row in range(n):
            byte = self.mem[(self.i + row) & 0xFFFF]
            ty = (y + row) % self.h  # classic CHIP-8 sprites wrap
            for bit in range(8):
                if byte & (0x80 >> bit):
                    tx = (x + bit) % self.w
                    self.rows[ty] ^= 1 << (self.w - 1 - tx)

    def run(self, stop_pc):
        while self.pc != stop_pc:
            op = (self.mem[self.pc] << 8) | self.mem[self.pc + 1]
            self.step(op)
            if op & 0xFFF0 == 0xF00A:  # WAITKEY: the test screen is final
                return
        # fallthrough to stop handled by caller

    def step(self, op):
        x, y, n = (op >> 8) & 0xF, (op >> 4) & 0xF, op & 0xF
        nn, nnn = op & 0xFF, op & 0xFFF
        self.pc += 2
        if op == 0x00E0:
            self.clear()
        elif op == 0x00EE:
            self.pc = self.stack.pop()
        elif op == 0x00FE:
            self.set_res(64, 32)
        elif op == 0x00FF:
            self.set_res(128, 64)
        elif 0x00C0 <= op <= 0x00CF:
            self.scroll_down(n)
        elif 0x00D0 <= op <= 0x00DF:
            self.scroll_up(n)
        elif op == 0x00FB:
            self.scroll_right(4)
        elif op == 0x00FC:
            self.scroll_left(4)
        elif (op & 0xF000) == 0xA000:
            self.i = nnn
        elif (op & 0xF000) == 0x1000:
            self.pc = nnn
        elif (op & 0xF000) == 0x2000:
            self.stack.append(self.pc)
            self.pc = nnn
        elif (op & 0xF000) == 0x3000:
            if self.v[x] == nn:
                self.pc += 2
        elif (op & 0xF000) == 0x4000:
            if self.v[x] != nn:
                self.pc += 2
        elif (op & 0xF000) == 0x5000:
            if self.v[x] == self.v[y]:
                self.pc += 2
        elif (op & 0xF000) == 0x6000:
            self.v[x] = nn
        elif (op & 0xF000) == 0x7000:
            self.v[x] = (self.v[x] + nn) & 0xFF
        elif (op & 0xF000) == 0x8000 and (op & 0xF) == 0:
            self.v[x] = self.v[y]
        elif (op & 0xF000) == 0x9000:
            if self.v[x] != self.v[y]:
                self.pc += 2
        elif (op & 0xF000) == 0xD000:
            self.sprite(self.v[x], self.v[y], op & 0xF)
        else:
            raise ValueError("unexpected opcode %04X at %04X" % (op, self.pc - 2))

    def ppm(self):
        out = bytearray(b"P6\n%d %d\n255\n" % (self.w, self.h))
        for r in self.rows:
            for x in range(self.w):
                v = 255 if (r >> (self.w - 1 - x)) & 1 else 0
                out += bytes((v, v, v))
        return bytes(out)


def write_png(path, m, scale):
    bg, fg = (0x99, 0x66, 0x00, 0xFF), (0xFF, 0xCC, 0x00, 0xFF)
    w, h = m.w * scale, m.h * scale
    raw = bytearray()
    for y in range(m.h):
        row = bytearray()
        for x in range(m.w):
            px = fg if (m.rows[y] >> (m.w - 1 - x)) & 1 else bg
            row += bytes(px) * scale
        for _ in range(scale):
            raw += b"\x00" + row

    def chunk(typ, data):
        c = struct.pack(">I", len(data)) + typ + data
        return c + struct.pack(">I", zlib.crc32(typ + data) & 0xFFFFFFFF)

    ihdr = struct.pack(">IIBBBBB", w, h, 8, 6, 0, 0, 0)
    png = (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr)
           + chunk(b"IDAT", zlib.compress(bytes(raw), 9)) + chunk(b"IEND", b""))
    with open(path, "wb") as f:
        f.write(png)


def main(argv):
    if len(argv) < 2 or argv[1] not in ROUTINES:
        sys.exit(__doc__)
    start, stop, w, h = ROUTINES[argv[1]]
    rom = open("roms/8-scrolling.ch8", "rb").read()
    m = Machine(rom, w, h)
    m.pc = start
    m.run(stop)
    ppm = png = None
    scale = 12
    if "--screenshot" in argv:
        ppm = argv[argv.index("--screenshot") + 1]
        with open(ppm, "wb") as f:
            f.write(m.ppm())
    if "--png" in argv:
        png = argv[argv.index("--png") + 1]
        if "--scale" in argv:
            scale = int(argv[argv.index("--scale") + 1])
        write_png(png, m, scale)
    if not ppm and not png:
        sys.exit("nothing to write: pass --screenshot and/or --png")
    print("xo3_ref: %s simulated (%dx%d)" % (argv[1], m.w, m.h))


if __name__ == "__main__":
    main(sys.argv)