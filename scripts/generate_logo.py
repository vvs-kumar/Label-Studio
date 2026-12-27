"""Generate a crisp modern curved Label Studio logo (PNG + multi-size ICO + Inno Setup BMP banners) using pure Python stdlib."""
import math
import os
import struct
import zlib

os.makedirs(r"f:\AI Coders\Label\assets", exist_ok=True)


def write_png(path, w, h, rgba_bytes):
    def chunk(tag, data):
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)

    raw = bytearray()
    stride = w * 4
    for y in range(h):
        raw.append(0)
        raw.extend(rgba_bytes[y * stride:(y + 1) * stride])
    png = b"\x89PNG\r\n\x1a\n"
    png += chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 6, 0, 0, 0))
    png += chunk(b"IDAT", zlib.compress(bytes(raw), 9))
    png += chunk(b"IEND", b"")
    with open(path, "wb") as f:
        f.write(png)
    return png


def write_bmp24(path, w, h, rgb_fn):
    row_pad = (4 - (w * 3) % 4) % 4
    data = bytearray()
    for y in range(h - 1, -1, -1):
        for x in range(w):
            r, g, b = rgb_fn(x, y, w, h)
            data.extend((b, g, r))
        data.extend(b"\x00" * row_pad)
    file_size = 54 + len(data)
    hdr = struct.pack("<2sIHHI", b"BM", file_size, 0, 0, 54)
    dib = struct.pack("<IIIHHIIIIII", 40, w, h, 1, 24, 0, len(data), 2835, 2835, 0, 0)
    with open(path, "wb") as f:
        f.write(hdr + dib + data)


def clamp(v, lo=0.0, hi=1.0):
    return lo if v < lo else hi if v > hi else v


def lerp(a, b, t):
    return a + (b - a) * t


def sd_round_rect(px, py, cx, cy, hw, hh, r):
    qx = abs(px - cx) - hw + r
    qy = abs(py - cy) - hh + r
    ox = max(qx, 0.0)
    oy = max(qy, 0.0)
    return math.hypot(ox, oy) + min(max(qx, qy), 0.0) - r


def render_logo(size):
    buf = bytearray(size * size * 4)
    s = float(size)
    inv = 1.0 / s
    aa = 1.25 / s

    for y in range(size):
        py = (y + 0.5) * inv
        for x in range(size):
            px = (x + 0.5) * inv

            # Outer rounded-square Antigravity indigo-to-blue gradient badge
            d_bg = sd_round_rect(px, py, 0.5, 0.5, 0.45, 0.45, 0.19)
            a_bg = clamp(0.5 - d_bg / aa)
            if a_bg <= 0.0:
                continue

            t = clamp(px * 0.55 + py * 0.55)
            # Deep electric blue (#3B82F6) -> Antigravity indigo (#4F46E5) -> crisp cyan glow
            r = lerp(47.0, 99.0, t)
            g = lerp(128.0, 102.0, t)
            b = lerp(247.0, 241.0, t)

            # Subtle top-left specular sheen
            glow = clamp(1.0 - math.hypot(px - 0.28, py - 0.22) * 1.45)
            r = lerp(r, 145.0, glow * 0.35)
            g = lerp(g, 198.0, glow * 0.35)
            b = lerp(b, 255.0, glow * 0.35)

            # Inner crisp white rounded label card
            d_card = sd_round_rect(px, py, 0.50, 0.52, 0.31, 0.24, 0.055)
            a_card = clamp(0.5 - d_card / aa)

            # Card drop shadow
            d_sh = sd_round_rect(px, py, 0.50, 0.545, 0.31, 0.24, 0.055)
            a_sh = clamp(0.5 - d_sh / (aa * 3.5)) * 0.22
            r, g, b = r * (1.0 - a_sh), g * (1.0 - a_sh), b * (1.0 - a_sh)

            # Small punch hole at top center of badge (shipping/hang-tag feel)
            d_hole = math.hypot(px - 0.5, py - 0.18) - 0.036
            a_hole = clamp(0.5 - d_hole / aa)

            if a_card > 0.0:
                cr, cg, cb = 250.0, 252.0, 255.0

                # Top navy header bar inside the label card
                if py < 0.38:
                    cr, cg, cb = 22.0, 32.0, 58.0

                # Crisp vertical barcode bars (bottom-left of label)
                if 0.43 <= py <= 0.69:
                    bars = [
                        (0.245, 0.268), (0.280, 0.292), (0.305, 0.332),
                        (0.345, 0.358), (0.371, 0.398), (0.411, 0.423),
                        (0.436, 0.456), (0.469, 0.495), (0.508, 0.522),
                    ]
                    for x0, x1 in bars:
                        if x0 <= px <= x1:
                            cr, cg, cb = 20.0, 28.0, 48.0
                            break

                # Crisp mini QR block (bottom-right of label)
                qx0, qy0, qsize = 0.575, 0.43, 0.185
                if qx0 <= px <= qx0 + qsize and qy0 <= py <= qy0 + qsize:
                    u = (px - qx0) / qsize
                    v = (py - qy0) / qsize
                    gx = int(u * 5.0)
                    gy = int(v * 5.0)
                    # Classic QR finder pattern aesthetic
                    pattern = [
                        [1, 1, 0, 1, 1],
                        [1, 0, 1, 0, 1],
                        [0, 1, 1, 1, 0],
                        [1, 0, 1, 0, 1],
                        [1, 1, 0, 1, 1],
                    ]
                    if pattern[min(gy, 4)][min(gx, 4)]:
                        cr, cg, cb = 47.0, 108.0, 232.0

                r = lerp(r, cr, a_card)
                g = lerp(g, cg, a_card)
                b = lerp(b, cb, a_card)

            # Punch hole cutout overlay
            if a_hole > 0.0:
                r = lerp(r, 255.0, a_hole * 0.92)
                g = lerp(g, 255.0, a_hole * 0.92)
                b = lerp(b, 255.0, a_hole * 0.92)

            i = (y * size + x) * 4
            buf[i] = int(clamp(r, 0, 255))
            buf[i + 1] = int(clamp(g, 0, 255))
            buf[i + 2] = int(clamp(b, 0, 255))
            buf[i + 3] = int(clamp(a_bg * 255.0, 0, 255))
    return bytes(buf)


def write_ico(path, sizes=(16, 32, 48, 64, 128, 256)):
    png_entries = []
    for sz in sizes:
        rgba = render_logo(sz)
        png_path = rf"f:\AI Coders\Label\assets\label_studio_{sz}.png"
        png_bytes = write_png(png_path, sz, sz, rgba)
        if sz not in (64, 256):
            os.remove(png_path)
        png_entries.append((sz, png_bytes))

    # Multi-resolution ICO header (PNG-compressed entries supported on Vista/7/8/10/11)
    header = struct.pack("<HHH", 0, 1, len(png_entries))
    offset = 6 + 16 * len(png_entries)
    dirs = bytearray()
    payload = bytearray()
    for sz, pbytes in png_entries:
        w = 0 if sz >= 256 else sz
        h = 0 if sz >= 256 else sz
        dirs += struct.pack("<BBBBHHII", w, h, 0, 0, 1, 32, len(pbytes), offset)
        payload += pbytes
        offset += len(pbytes)
    with open(path, "wb") as f:
        f.write(header + dirs + payload)


# Build icons
write_ico(r"f:\AI Coders\Label\assets\label_studio.ico")

# Write raw 64x64 RGBA for zero-dependency embedding in egui window icon
with open(r"f:\AI Coders\Label\assets\icon_64.rgba", "wb") as f:
    f.write(render_logo(64))

# Build Inno Setup wizard sidebar banner (164x314) & small top-right icon (55x58)
def banner_px(x, y, w, h):
    t = y / float(h)
    u = x / float(w)
    r = lerp(19.0, 42.0, t)
    g = lerp(24.0, 72.0, t)
    b = lerp(42.0, 168.0, t)
    glow = clamp(1.0 - math.hypot(u - 0.5, t - 0.25) * 1.4)
    r = lerp(r, 99.0, glow * 0.4)
    g = lerp(g, 132.0, glow * 0.4)
    b = lerp(b, 247.0, glow * 0.4)
    return int(clamp(r, 0, 255)), int(clamp(g, 0, 255)), int(clamp(b, 0, 255))

write_bmp24(r"f:\AI Coders\Label\assets\wizard_banner.bmp", 164, 314, banner_px)

small_rgba = render_logo(55)
def small_px(x, y, w, h):
    sy = min(y, 54)
    i = (sy * 55 + x) * 4
    a = small_rgba[i + 3] / 255.0
    r = lerp(255.0, small_rgba[i], a)
    g = lerp(255.0, small_rgba[i + 1], a)
    b = lerp(255.0, small_rgba[i + 2], a)
    return int(r), int(g), int(b)

write_bmp24(r"f:\AI Coders\Label\assets\wizard_small.bmp", 55, 58, small_px)

print("Generated label_studio.ico, label_studio_256.png, icon_64.rgba, wizard_banner.bmp, wizard_small.bmp!")
