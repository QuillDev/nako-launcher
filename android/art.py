"""Bake the TV scrims at build time, so each visit needs one texture."""
from pathlib import Path
import sys

from PIL import Image, ImageDraw, ImageFont, ImageOps

source, out = map(Path, sys.argv[1:])
size = (1280, 720)
stops = [(0.39, (7, 7, 22, 0)), (0.48, (7, 7, 22, 41)),
         (0.62, (6, 7, 16, 173)), (0.90, (7, 7, 10, 235))]
shade = Image.new("RGBA", (1, size[1]))
for y in range(size[1]):
    t = (y + 0.5) / size[1]
    for (lo, a), (hi, b) in zip(stops, stops[1:]):
        if t <= hi:
            break
    k = min(1, max(0, (t - lo) / (hi - lo)))
    shade.putpixel((0, y), tuple(round(i + k * (j - i)) for i, j in zip(a, b)))

clock = Image.new("RGBA", size, (7, 9, 26, 0))
mask = Image.radial_gradient("L").resize((820, 288)).point(lambda n: (255 - n) * 158 / 255)
clock.paste((7, 9, 26, 255), (729, -101, 1549, 187), mask)
overlay = Image.alpha_composite(shade.resize(size), clock)
for name in ("vinyl.jpg", "arcade.jpg", "cat.jpg", "fireflies.jpg", "handheld.jpg"):
    photo = ImageOps.fit(Image.open(source / name).convert("RGBA"), size, Image.Resampling.LANCZOS)
    Image.alpha_composite(photo, overlay).convert("RGB").save(out / "assets" / name, quality=95)

banner = Image.new("RGB", (320, 180), "#1c1924")
ImageDraw.Draw(banner).text((160, 90), "nako launcher", anchor="mm", fill="#fafafa",
                            font=ImageFont.load_default(size=34))
banner.save(out / "res/drawable-xhdpi/banner.png")
