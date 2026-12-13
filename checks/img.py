#!/usr/bin/env python3
"""checks/img.py — picture compare for the checks/ harness. Stdlib only (no pip).

load(path)      decode a REFERENCES.md reference screen (PNG via zlib, GIF via
                LZW) into an RGB grid: list of rows of (r, g, b) tuples.
                Multi-frame GIFs: the first frame (the title screen). PNG:
                non-interlaced, color types 0/2/3/6, depths 1/2/4/8 (16 and
                interlace fail loudly). GIF: first image, LCT or GCT, de-interlaced.
compare(ppm, ref, max_diff)
                diff a headless P6 PPM (64x32 / 128x64) against a reference:
                both binarized at luma >= 127, reference downscaled to the PPM
                size by block majority when sizes differ (the 12x Timendus
                pictures are 768x384); print "checks/img.py: N/M pixels differ",
                return 0 within max_diff differing pixels else 1.
CLI:  python3 checks/img.py <render.ppm> <reference> [max_diff]
      python3 checks/img.py --selftest
"""
import struct
import sys
import zlib

LUMA_CUT = 127


def _luma_bin(px):
    r, g, b = px
    return 1 if (r * 299 + g * 587 + b * 114) // 1000 >= LUMA_CUT else 0


def _binarize(grid):
    return [[_luma_bin(px) for px in row] for row in grid]


def _bit(line, x, depth):
    if depth == 8:
        return line[x]
    byte = line[(x * depth) // 8]
    shift = 8 - depth * ((x % (8 // depth)) + 1)
    return (byte >> shift) & ((1 << depth) - 1)


def _unfilter(raw, w, h, stride, bpp):
    out = bytearray(h * stride)
    prev = bytearray(stride)
    p = 0
    for y in range(h):
        f = raw[p]
        p += 1
        line = bytearray(raw[p:p + stride])
        p += stride
        if len(line) != stride:
            raise ValueError("truncated PNG scanline %d" % y)
        if f == 1:
            for i in range(bpp, stride):
                line[i] = (line[i] + line[i - bpp]) & 255
        elif f == 2:
            for i in range(stride):
                line[i] = (line[i] + prev[i]) & 255
        elif f == 3:
            for i in range(stride):
                a = line[i - bpp] if i >= bpp else 0
                line[i] = (line[i] + ((a + prev[i]) >> 1)) & 255
        elif f == 4:
            for i in range(stride):
                a = line[i - bpp] if i >= bpp else 0
                b = prev[i]
                c = prev[i - bpp] if i >= bpp else 0
                pa, pb, pc = abs(b - c), abs(a - c), abs(a + b - 2 * c)
                pr = a if (pa <= pb and pa <= pc) else (b if pb <= pc else c)
                line[i] = (line[i] + pr) & 255
        elif f != 0:
            raise ValueError("bad PNG filter %d" % f)
        out[y * stride:(y + 1) * stride] = line
        prev = line
    return out


def _png_rgb(data):
    if data[:8] != b"\x89PNG\r\n\x1a\n":
        raise ValueError("not a PNG")
    pos = 8
    ihdr = plte = None
    idat = bytearray()
    while pos + 8 <= len(data):
        ln = struct.unpack(">I", data[pos:pos + 4])[0]
        typ = data[pos + 4:pos + 8]
        body = data[pos + 8:pos + 8 + ln]
        if typ == b"IHDR":
            ihdr = body
        elif typ == b"PLTE":
            plte = body
        elif typ == b"IDAT":
            idat += body
        pos += 12 + ln
        if typ == b"IEND":
            break
    if ihdr is None or not idat:
        raise ValueError("PNG missing IHDR/IDAT")
    w, h, depth, ctype, _comp, _filt, inter = struct.unpack(">IIBBBBB", ihdr)
    if inter:
        raise ValueError("interlaced PNG unsupported")
    channels = {0: 1, 2: 3, 3: 1, 4: 2, 6: 4}[ctype]
    if ctype == 3 and depth not in (1, 2, 4, 8):
        raise ValueError("palette PNG depth %d unsupported" % depth)
    if ctype != 3 and depth != 8:
        raise ValueError("non-palette PNG depth %d unsupported" % depth)
    stride = (w * depth * channels + 7) // 8
    raw = zlib.decompress(bytes(idat))
    px = _unfilter(raw, w, h, stride, max(1, (depth * channels) // 8))
    grid = []
    for y in range(h):
        base = y * stride
        row = []
        for x in range(w):
            if ctype == 3:
                i = px[base + x] if depth == 8 else _bit(px[base:base + stride], x, depth)
                row.append(tuple(plte[i * 3:i * 3 + 3]))
            elif ctype == 0:
                v = px[base + x]
                row.append((v, v, v))
            elif ctype == 2:
                row.append(tuple(px[base + x * 3:base + x * 3 + 3]))
            else:  # 4 (gray+alpha) / 6 (RGBA): alpha ignored (screens are opaque)
                row.append(tuple(px[base + x * channels:base + x * channels + 3]))
        grid.append(row)
    return grid


def _lzw(blob, mincode):
    clear = 1 << mincode
    eoi = clear + 1
    width = mincode + 1
    table = {i: bytes([i]) for i in range(clear)}
    nxt = eoi + 1
    out = bytearray()
    prev = None
    bitpos = 0
    nbits = len(blob) * 8
    while True:
        if bitpos + width > nbits:
            raise ValueError("truncated GIF LZW data")
        code = 0
        for i in range(width):
            code |= ((blob[bitpos >> 3] >> (bitpos & 7)) & 1) << i
            bitpos += 1
        if code == clear:
            table = {i: bytes([i]) for i in range(clear)}
            nxt = eoi + 1
            width = mincode + 1
            prev = None
            continue
        if code == eoi:
            break
        if prev is None:
            if code not in table:
                raise ValueError("bad GIF LZW code")
            out += table[code]
            prev = code
            continue
        if code in table:
            entry = table[code]
        elif code == nxt:
            entry = table[prev] + table[prev][:1]
        else:
            raise ValueError("bad GIF LZW code")
        out += entry
        table[nxt] = table[prev] + entry[:1]
        nxt += 1
        if nxt >= (1 << width) and width < 12:
            width += 1
        prev = code
    return out


def _gif_rgb(data):
    if data[:6] not in (b"GIF87a", b"GIF89a"):
        raise ValueError("not a GIF")
    w, h = struct.unpack("<HH", data[6:10])
    flags = data[10]
    gct = None
    pos = 13
    if flags & 0x80:
        n = 2 << (flags & 7)
        gct = data[pos:pos + n * 3]
        pos += n * 3
    while pos < len(data):
        b = data[pos]
        if b == 0x21:  # extension: skip sub-blocks
            pos += 2
            while data[pos] != 0:
                pos += 1 + data[pos]
            pos += 1
        elif b == 0x2C:  # first image descriptor
            left, top = struct.unpack("<HH", data[pos + 1:pos + 5])
            iw, ih = struct.unpack("<HH", data[pos + 5:pos + 9])
            iflags = data[pos + 9]
            p = pos + 10
            lct = None
            if iflags & 0x80:
                n = 2 << (iflags & 7)
                lct = data[p:p + n * 3]
                p += n * 3
            mincode = data[p]
            p += 1
            blob = bytearray()
            while data[p] != 0:
                n = data[p]
                blob += data[p + 1:p + 1 + n]
                p += 1 + n
            colors = lct or gct
            if not colors:
                raise ValueError("GIF image without color table")
            raw = _lzw(bytes(blob), mincode)
            stride = (iw + 1) // 2 if (iflags & 0x40) else iw
            if len(raw) < ih * stride:
                raise ValueError("truncated GIF image data")
            rows = []
            for y in range(ih):
                line = raw[y * stride:y * stride + iw]
                rows.append([tuple(colors[line[x] * 3:line[x] * 3 + 3])
                             for x in range(iw)])
            if iflags & 0x40:
                order = []
                for start, step in ((0, 8), (4, 8), (2, 4), (1, 2)):
                    order.extend(range(start, ih, step))
                rows = [rows[i] for i in order]
            grid = [[(0, 0, 0)] * w for _ in range(h)]
            for y in range(ih):
                if 0 <= top + y < h:
                    grid[top + y][left:left + iw] = rows[y][:w - left]
            return grid
        elif b == 0x3B:
            break
        else:
            raise ValueError("unexpected GIF block 0x%02x" % b)
    raise ValueError("GIF has no image")


def load(path):
    """Decode a reference screen (PNG or GIF) into an RGB grid."""
    with open(path, "rb") as f:
        data = f.read()
    if data[:8] == b"\x89PNG\r\n\x1a\n":
        return _png_rgb(data)
    if data[:6] in (b"GIF87a", b"GIF89a"):
        return _gif_rgb(data)
    if data[:2] == b"P6":
        return _load_ppm(path)
    raise ValueError("unsupported reference format: %s" % path)


def _load_ppm(path):
    with open(path, "rb") as f:
        data = f.read()
    if data[:2] != b"P6":
        raise ValueError("%s: only binary P6 PPM supported" % path)
    pos = 2
    vals = []
    while len(vals) < 3:
        while pos < len(data) and (data[pos:pos + 1] == b"#" or data[pos:pos + 1].isspace()):
            if data[pos:pos + 1] == b"#":
                while pos < len(data) and data[pos] != 0x0A:
                    pos += 1
            else:
                pos += 1
        s = pos
        while pos < len(data) and 0x30 <= data[pos] <= 0x39:
            pos += 1
        if pos == s:
            raise ValueError("%s: bad PPM header" % path)
        vals.append(int(data[s:pos]))
    if data[pos:pos + 1].isspace():
        pos += 1
    w, h, mx = vals
    if mx != 255:
        raise ValueError("%s: PPM maxval must be 255" % path)
    body = data[pos:pos + w * h * 3]
    if len(body) != w * h * 3:
        raise ValueError("%s: truncated PPM (%d of %d bytes)" % (path, len(body), w * h * 3))
    return [[tuple(body[(y * w + x) * 3:(y * w + x) * 3 + 3]) for x in range(w)]
            for y in range(h)]


def _majority_downscale(bits, w, h):
    rh, rw = len(bits), len(bits[0])
    out = []
    for y in range(h):
        y0, y1 = y * rh // h, max(y * rh // h + 1, (y + 1) * rh // h)
        row = []
        for x in range(w):
            x0, x1 = x * rw // w, max(x * rw // w + 1, (x + 1) * rw // w)
            on = sum(bits[sy][sx] for sy in range(y0, y1) for sx in range(x0, x1))
            row.append(1 if on * 2 > (y1 - y0) * (x1 - x0) else 0)
        out.append(row)
    return out


def compare(ppm_path, ref_path, max_diff=0):
    """Diff a P6 PPM against a reference; print N/M; return 0 within max_diff else 1."""
    grid = _load_ppm(ppm_path)
    h = len(grid)
    w = len(grid[0]) if h else 0
    ref = _binarize(load(ref_path))
    if (len(ref[0]) if ref else 0, len(ref)) != (w, h):
        ref = _majority_downscale(ref, w, h)
    n = sum(1 for y in range(h) for x in range(w)
            if _luma_bin(grid[y][x]) != ref[y][x])
    print("checks/img.py: %d/%d pixels differ" % (n, w * h))
    return 0 if n <= max_diff else 1


def _write_ppm(path, grid):
    h, w = len(grid), len(grid[0])
    with open(path, "wb") as f:
        f.write(("P6\n%d %d\n255\n" % (w, h)).encode())
        f.write(bytes(c for row in grid for px in row for c in px))


def _selftest():
    """Two tiny PPMs under /tmp: identical -> 0, one flipped pixel -> 1."""
    grid = [[(255, 255, 255), (0, 0, 0), (255, 255, 255), (0, 0, 0)],
            [(0, 0, 0), (255, 255, 255), (0, 0, 0), (255, 255, 255)]]
    a, b = "/tmp/img-selftest-a.ppm", "/tmp/img-selftest-b.ppm"
    _write_ppm(a, grid)
    _write_ppm(b, grid)
    ok = compare(a, b) == 0
    flipped = [row[:] for row in grid]
    flipped[1][1] = (0, 0, 0)
    _write_ppm(b, flipped)
    ok = ok and compare(a, b) == 1
    print("checks/img.py selftest: %s" % ("OK" if ok else "FAILED"))
    return 0 if ok else 1


def main(argv):
    if len(argv) == 2 and argv[1] == "--selftest":
        return _selftest()
    if len(argv) not in (3, 4):
        print("usage: python3 checks/img.py <render.ppm> <reference> [max_diff]",
              file=sys.stderr)
        print("       python3 checks/img.py --selftest", file=sys.stderr)
        return 2
    max_diff = int(argv[3]) if len(argv) == 4 else 0
    return compare(argv[1], argv[2], max_diff)


if __name__ == "__main__":
    try:
        sys.exit(main(sys.argv))
    except (ValueError, OSError, struct.error, IndexError) as e:
        print("checks/img.py: error: %s" % e, file=sys.stderr)
        sys.exit(2)
