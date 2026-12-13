#!/usr/bin/env python3
"""Draw RustPet's app icons from the sprite sheet (`make icons`).

The icon is the Baby Dragon sprite from assets/sprites.txt, scaled up by whole
numbers so its pixels stay crisp. Writes:

  linux/icons/hicolor/<n>x<n>/apps/<APP_ID>.png   desktop icons (KDE, GNOME)
  linux/icons/hicolor/scalable/apps/<APP_ID>.svg  the same, as pixel squares
  android/res/mipmap-<dpi>/ic_launcher.png        launcher icon before Android 8
  android/res/mipmap-<dpi>/ic_launcher_foreground.png
                                                  adaptive icon layer, Android 8+

Standard library only. Run from the repository root.
"""
import struct
import zlib
from pathlib import Path

APP_ID = "io.github.jasonbatson.rustpet"
SPRITE, PALETTES = "dragon", ["dragon", "common"]
# Gold tile behind the dragon on Android (also in android/res/values/).
BACKGROUND = (0xF3, 0xC9, 0x5B, 255)


def load_sprite():
    pals, sprites, cur = {}, {}, None
    for line in Path("assets/sprites.txt").read_text().splitlines():
        line = line.rstrip()
        if line.startswith("!pal "):
            t = line.split()
            pals[t[1]] = {t[i]: t[i + 1] for i in range(2, len(t), 2)}
        elif line.startswith("@"):
            cur = sprites[line[1:].strip()] = []
        elif not line or line.startswith(("#", "!")):
            cur = None
        elif cur is not None:
            cur.append(line)

    def colour(ch):
        hexrgb = next(pals[p][ch] for p in PALETTES if ch in pals.get(p, {}))
        return tuple(bytes.fromhex(hexrgb)) + (255,)

    return [[None if ch == "." else colour(ch) for ch in row] for row in sprites[SPRITE]]


def canvas(size, fill=(0, 0, 0, 0)):
    return [[fill] * size for _ in range(size)]


def stamp(img, sprite, scale, ox, oy):
    for y, row in enumerate(sprite):
        for x, c in enumerate(row):
            if c:
                for dy in range(scale):
                    for dx in range(scale):
                        img[oy + y * scale + dy][ox + x * scale + dx] = c


def rounded_tile(size, radius, fill):
    """A rounded square, with anti-aliased corners (4x4 samples a pixel)."""
    img = canvas(size)
    for y in range(size):
        for x in range(size):
            inside = 0
            for sy in range(4):
                for sx in range(4):
                    px, py = x + (sx + 0.5) / 4, y + (sy + 0.5) / 4
                    cx = min(max(px, radius), size - radius)
                    cy = min(max(py, radius), size - radius)
                    inside += (px - cx) ** 2 + (py - cy) ** 2 <= radius**2
            if inside:
                img[y][x] = fill[:3] + (round(fill[3] * inside / 16),)
    return img


def write_png(path, img):
    path.parent.mkdir(parents=True, exist_ok=True)
    raw = b"".join(b"\0" + bytes(v for px in row for v in px) for row in img)

    def chunk(kind, data):
        body = kind + data
        return struct.pack(">I", len(data)) + body + struct.pack(">I", zlib.crc32(body))

    h, w = len(img), len(img[0])
    path.write_bytes(
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 6, 0, 0, 0))
        + chunk(b"IDAT", zlib.compress(raw, 9))
        + chunk(b"IEND", b"")
    )


def write_svg(path, sprite):
    rects = []
    for y, row in enumerate(sprite):
        x = 0
        while x < len(row):
            c, n = row[x], 1
            while x + n < len(row) and row[x + n] == c:
                n += 1
            if c:
                fill = "#%02x%02x%02x" % c[:3]
                rects.append(f'<rect x="{x}" y="{y}" width="{n}" height="1" fill="{fill}"/>')
            x += n
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(
        '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" '
        'shape-rendering="crispEdges">\n' + "\n".join(rects) + "\n</svg>\n"
    )


def main():
    sprite = load_sprite()
    assert len(sprite) == 16 and all(len(r) == 16 for r in sprite)

    # Desktop: the bare dragon. Sizes that 16 doesn't divide get the 1x
    # sprite centred, as blurry pixel art looks worse than a margin.
    hicolor = Path("linux/icons/hicolor")
    for size in (16, 22, 24, 32, 48, 64, 128, 256):
        scale = size // 16 if size % 16 == 0 else 1
        img = canvas(size)
        off = (size - 16 * scale) // 2
        stamp(img, sprite, scale, off, off)
        write_png(hicolor / f"{size}x{size}/apps/{APP_ID}.png", img)
    write_svg(hicolor / f"scalable/apps/{APP_ID}.svg", sprite)

    # Android, per density (1x = mdpi). A legacy icon is a 48 dp gold tile with
    # the dragon at 2/3 size; an adaptive foreground is 108 dp with the dragon
    # inside the 66 dp safe zone that every launcher mask keeps.
    for dpi, mult in (("m", 2), ("h", 3), ("xh", 4), ("xxh", 6), ("xxxh", 8)):
        res = Path(f"android/res/mipmap-{dpi}dpi")
        size = 24 * mult
        img = rounded_tile(size, size * 0.18, BACKGROUND)
        stamp(img, sprite, mult, size // 6, size // 6)
        write_png(res / "ic_launcher.png", img)

        size = 54 * mult
        img = canvas(size)
        stamp(img, sprite, 2 * mult, (size - 32 * mult) // 2, (size - 32 * mult) // 2)
        write_png(res / "ic_launcher_foreground.png", img)


if __name__ == "__main__":
    main()
