"""Octane for Kick logo: derives the app icons from art/logo-source.jpg (the artwork on a white background).
White becomes transparent (alpha = darkness, so the rounded corners stay smooth); the webOS icons are
full-bleed squares like Octane for Twitch's (art/logo.py there). Run: python art/logo.py (needs Pillow)."""
import os
from PIL import Image, ImageDraw, ImageFont

# The artwork's green (~#00FE00) darkened slightly so it is clearly not Kick's brand green (#53FC18):
# every channel scaled by the same factor keeps the hue and saturation and lowers the lightness by 13 %.
DARKEN = 0.87

here = os.path.dirname(os.path.abspath(__file__))
src = Image.open(os.path.join(here, "logo-source.jpg")).convert("RGB")

# White -> transparent. Over white, a pixel is c*a + 255*(1-a); the artwork is black/green, so its
# darkest channel is ~0 and a = 1 - min(r,g,b)/255. JPEG noise in the white margin is cut to 0.
px = src.load()
w, h = src.size
out = Image.new("RGBA", (w, h))
op = out.load()
for y in range(h):
    for x in range(w):
        r, g, b = px[x, y]
        m = min(r, g, b)
        a = 0 if m > 245 else 255 - m
        if a >= 180:  # JPEG noise inside the artwork (alpha down to ~200): opaque; only the edge stays soft
            a = 255
        if a == 0:
            op[x, y] = (0, 0, 0, 0)
        else:
            un = lambda c: max(0, min(255, round((c - (255 - a)) * 255 / a)))
            op[x, y] = (round(un(r) * DARKEN), round(un(g) * DARKEN), round(un(b) * DARKEN), a)

box = out.getchannel("A").point(lambda v: 255 if v > 128 else 0).getbbox()
mark = out.crop(box)
side = max(mark.size)
sq = Image.new("RGBA", (side, side), (0, 0, 0, 0))
sq.paste(mark, ((side - mark.size[0]) // 2, (side - mark.size[1]) // 2))

rounded = sq.resize((1024, 1024), Image.LANCZOS)
rounded.save(os.path.join(here, "octane-kick-1024.png"))       # rounded, transparent corners
rounded.resize((96, 96), Image.LANCZOS).save(os.path.join(here, "logo-menu.png"))  # the menu's brand mark

# webOS launcher icons: full-bleed square (the black fills the corners), as in Twitch's pkg/.
full = Image.new("RGBA", sq.size, (0, 0, 0, 255))
full.alpha_composite(sq)
for size, name in ((80, "icon.png"), (130, "largeIcon.png")):
    full.resize((size, size), Image.LANCZOS).save(os.path.join(here, name))

# Android TV / Google TV launcher icons (mipmaps, API 26+ adaptive foreground, Leanback banner).
res = os.path.join(here, "..", "android", "app", "src", "main", "res")
for density, px in (("mdpi", 48), ("hdpi", 72), ("xhdpi", 96), ("xxhdpi", 144), ("xxxhdpi", 192)):
    d = os.path.join(res, f"mipmap-{density}")
    os.makedirs(d, exist_ok=True)
    rounded.resize((px, px), Image.LANCZOS).save(os.path.join(d, "ic_launcher.png"))

# Adaptive icon foreground (432x432): the mark stays inside the 66/108 dp safe circle (264 px).
os.makedirs(os.path.join(res, "drawable"), exist_ok=True)
fg = Image.new("RGBA", (432, 432), (0, 0, 0, 0))
mark_fg = sq.resize((240, 240), Image.LANCZOS)
fg.alpha_composite(mark_fg, ((432 - 240) // 2, (432 - 240) // 2))
fg.save(os.path.join(res, "drawable", "ic_launcher_foreground.png"))

# Leanback TV banner (320x180): black background, mark on the left, "Octane" / "for Kick" in Inter.
banner = Image.new("RGBA", (320, 180), (0, 0, 0, 255))
mark_bn = sq.resize((104, 104), Image.LANCZOS)
banner.alpha_composite(mark_bn, (28, (180 - 104) // 2))
font_path = os.path.join(here, "..", "crates", "ok-webos", "pkg", "inter.ttf")
draw = ImageDraw.Draw(banner)
f_title = ImageFont.truetype(font_path, 38)
f_sub = ImageFont.truetype(font_path, 22)
draw.text((148, 52), "Octane", font=f_title, fill=(255, 255, 255, 255))
draw.text((150, 98), "for Kick", font=f_sub, fill=(185, 190, 200, 255))
banner.save(os.path.join(res, "drawable", "banner.png"))
print("box", box, "->", side, "px square")
