#!/usr/bin/env python3
"""TDD tests for checks/img.py (stdlib only; run: python3 checks/test_img.py).

Expected values for the real REFERENCES.md screens were measured INDEPENDENTLY
with ImageMagick on 2026-12-13 (commands in NOTES.md), not by our own decoder:
  convert .git/openloop-ref/ibm-logo.png -format "%c" histogram:info:
    -> 261792 px (153,102,0) + 33120 px (255,204,0); %[pixel:p{0,0}] = (153,102,0)
  convert '.git/openloop-ref/title.gif[0]' ... histogram -> 5478 (153,102,0)
    + 2714 (255,204,0); %[pixel:p{0,0}] = (255,204,0)
  convert .git/openloop-ref/square.png -> 230x136, %[pixel:p{0,0}] = (85,34,0)
"""
import os
import random
import re
import struct
import subprocess
import sys
import tempfile
import zlib
from collections import Counter

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
REFDIR = os.path.join(ROOT, ".git", "openloop-ref")
sys.path.insert(0, HERE)

import img  # noqa: E402  (the module under test; absent on the old tree = red)


def _ref(name):
    p = os.path.join(REFDIR, name)
    assert os.path.exists(p), "reference missing: %s" % p
    return p


def write_png(path, w, h, ctype, depth, rows, plte=None):
    """Write a PNG (encoder independent of img.py's decoder: filter bytes given)."""
    def chunk(typ, data):
        return (struct.pack(">I", len(data)) + typ + data
                + struct.pack(">I", zlib.crc32(typ + data) & 0xFFFFFFFF))
    ihdr = struct.pack(">IIBBBBB", w, h, depth, ctype, 0, 0, 0)
    out = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr)
    if plte:
        out += chunk(b"PLTE", plte)
    raw = b"".join(bytes([f]) + r for f, r in rows)
    out += chunk(b"IDAT", zlib.compress(raw)) + chunk(b"IEND", b"")
    with open(path, "wb") as f:
        f.write(out)


def write_ppm(path, grid):
    h, w = len(grid), len(grid[0])
    with open(path, "wb") as f:
        f.write(("P6\n%d %d\n255\n" % (w, h)).encode())
        f.write(bytes(c for row in grid for px in row for c in px))


def test_png_roundtrip_exact():
    # 3x2 RGB (ctype 2, depth 8). Row 1 stored with filter 2 (Up): stored =
    # actual - prev row (mod 256), decoder adds prev back; prev = row 0 below.
    r0 = bytes([255, 0, 0, 0, 255, 0, 0, 0, 255])
    r1_stored = bytes([1, 0, 255, 255, 1, 0, 0, 255, 1])
    with tempfile.TemporaryDirectory() as d:
        p = os.path.join(d, "t.png")
        write_png(p, 3, 2, 2, 8, [(0, r0), (2, r1_stored)])
        grid = img.load(p)
    assert len(grid) == 2 and len(grid[0]) == 3, (len(grid), len(grid[0]))
    assert grid[0] == [(255, 0, 0), (0, 255, 0), (0, 0, 255)], grid[0]
    assert grid[1] == [(0, 0, 255), (255, 0, 0), (0, 255, 0)], grid[1]


def test_png_palette_depth4_exact():
    # 4x1 palette PNG (ctype 3, depth 4) exercises nibble unpacking: bytes
    # 0x12, 0x01 over PLTE [black, white, red] -> indices 1,2,0,1.
    with tempfile.TemporaryDirectory() as d:
        p = os.path.join(d, "t.png")
        write_png(p, 4, 1, 3, 4, [(0, bytes([0x12, 0x01]))],
                  plte=bytes([0, 0, 0, 255, 255, 255, 255, 0, 0]))
        grid = img.load(p)
    assert grid == [[(255, 255, 255), (255, 0, 0), (0, 0, 0), (255, 255, 255)]], grid


def test_load_real_ibm_png():
    grid = img.load(_ref("ibm-logo.png"))
    assert len(grid) == 384 and len(grid[0]) == 768, (len(grid), len(grid[0]))
    c = Counter(tuple(px) for row in grid for px in row)
    assert c[(153, 102, 0)] == 261792 and c[(255, 204, 0)] == 33120, dict(c)
    assert grid[0][0] == (153, 102, 0) and grid[192][384] == (153, 102, 0)


def test_load_real_square_png():
    grid = img.load(_ref("square.png"))
    assert len(grid) == 136 and len(grid[0]) == 230, (len(grid), len(grid[0]))
    assert grid[0][0] == (85, 34, 0), grid[0][0]


def test_load_real_title_gif():
    grid = img.load(_ref("title.gif"))
    assert len(grid) == 64 and len(grid[0]) == 128, (len(grid), len(grid[0]))
    c = Counter(tuple(px) for row in grid for px in row)
    assert c[(153, 102, 0)] == 5478 and c[(255, 204, 0)] == 2714, dict(c)
    assert grid[0][0] == (255, 204, 0), grid[0][0]


def test_compare_identical_zero_and_one_flip():
    grid = [[(255, 255, 255), (0, 0, 0), (255, 255, 255), (0, 0, 0)],
            [(0, 0, 0), (255, 255, 255), (0, 0, 0), (255, 255, 255)]]
    with tempfile.TemporaryDirectory() as d:
        a, b = os.path.join(d, "a.ppm"), os.path.join(d, "b.ppm")
        write_ppm(a, grid)
        write_ppm(b, grid)
        assert img.compare(a, b) == 0, "identical must be within tolerance 0"
        flipped = [row[:] for row in grid]
        flipped[1][1] = (0, 0, 0)
        write_ppm(b, flipped)
        assert img.compare(a, b) == 1, "one flipped pixel must exceed tolerance 0"


def test_compare_block_majority_downscale():
    # 4x4 reference with uniform 2x2 blocks TL/BR white, TR/BL black; the 2x2
    # PPM matching the block majority is [W B; B W] -> 0 differ, one flip -> 1.
    W, B = (255, 255, 255), (0, 0, 0)
    rows4 = ((W, W, B, B), (W, W, B, B), (B, B, W, W), (B, B, W, W))
    rows = [(0, bytes(c for px in r for c in px)) for r in rows4]
    with tempfile.TemporaryDirectory() as d:
        ref = os.path.join(d, "ref.png")
        write_png(ref, 4, 4, 2, 8, rows)
        good, bad = os.path.join(d, "good.ppm"), os.path.join(d, "bad.ppm")
        write_ppm(good, [[W, B], [B, W]])
        write_ppm(bad, [[W, W], [B, W]])
        assert img.compare(good, ref) == 0
        assert img.compare(bad, ref) == 1


def test_cli_format_selftest_and_noise():
    script = os.path.join(HERE, "img.py")
    r = subprocess.run([sys.executable, script, "--selftest"],
                       capture_output=True, text=True)
    assert r.returncode == 0, r.stdout + r.stderr
    assert "pixels differ" in r.stdout, r.stdout
    with tempfile.TemporaryDirectory() as d:
        a, b = os.path.join(d, "a.ppm"), os.path.join(d, "b.ppm")
        grid = [[(255, 255, 255), (0, 0, 0)], [(0, 0, 0), (255, 255, 255)]]
        write_ppm(a, grid)
        write_ppm(b, grid)
        r = subprocess.run([sys.executable, script, a, b],
                           capture_output=True, text=True)
        assert r.returncode == 0, r.stdout + r.stderr
        assert re.search(r"^checks/img\.py: 0/4 pixels differ$", r.stdout.strip()), r.stdout
        write_ppm(b, [[(0, 0, 0), (0, 0, 0)], [(0, 0, 0), (255, 255, 255)]])
        r = subprocess.run([sys.executable, script, a, b],
                           capture_output=True, text=True)
        assert r.returncode == 1, r.stdout + r.stderr
        assert re.search(r"^checks/img\.py: 1/4 pixels differ$", r.stdout.strip()), r.stdout
        # wrong picture vs the REAL reference must fail (check can fail)
        rnd = random.Random(42)
        noisy = [[(rnd.randrange(256),) * 3 for _ in range(64)] for _ in range(32)]
        n = os.path.join(d, "noisy.ppm")
        write_ppm(n, noisy)
        r = subprocess.run([sys.executable, script, n, _ref("ibm-logo.png")],
                           capture_output=True, text=True)
        assert r.returncode == 1, r.stdout + r.stderr
        assert re.search(r"^checks/img\.py: [1-9]\d*/2048 pixels differ$",
                         r.stdout.strip()), r.stdout


def main():
    fails = 0
    for name in sorted(n for n in globals() if n.startswith("test_")):
        try:
            globals()[name]()
            print("%s: ok" % name)
        except AssertionError as e:
            fails += 1
            print("%s: FAIL %s" % (name, e))
    print("test_img: " + ("FAIL" if fails else "all passed"))
    return 1 if fails else 0


if __name__ == "__main__":
    sys.exit(main())
