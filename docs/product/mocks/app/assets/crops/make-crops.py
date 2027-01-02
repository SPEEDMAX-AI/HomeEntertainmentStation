#!/usr/bin/env python3
"""Cut the mock app's own stand-in crops: 2:3 game capsules and 1:1 show covers.

The repo's artwork is landscape - 16:9 stills under
`apps/web-launcher-mock/public/artwork` and 16:9 6x2 wallpaper sheets under
`.../public/wallpapers` (read-only: that tree belongs to the prototype line).
A 2:3 poster slot (59-games-wall) or a 1:1 cover slot (54-podcast-shows,
55-podcast-show) can only show such a source through a CSS `object-fit: cover`
guess, which is what the `zoom` / `objectPosition` per-tile crops were. This
script cuts the crop once, at the slot's own aspect, and writes it here; the
fixtures then name the crop through `assets.js` (`crops/<name>.jpg`).

Two kinds of source, two crop boxes:

  photo  a single picture: centre-crop the whole frame to the slot's aspect.
  sheet  one cell of a 6x2 wallpaper sheet of 320x540 tiles: crop that cell,
         then centre-crop it. Cropping the whole sheet instead would cut across
         four tiles and show their seams.

Run from docs/product/mocks/app (needs Pillow):

    python assets/crops/make-crops.py
"""

import os

from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.abspath(os.path.join(HERE, *[".."] * 6))
SOURCES = os.path.join(REPO, "apps", "web-launcher-mock", "public")

# 600 wide: the largest box any of these crops is drawn in is 300 px (the 55
# cover), so 2x is a sharp throw at every size the frames use.
SLOTS = {"2x3": (600, 900), "1x1": (600, 600)}

# out name -> (source tail under public/, cell (col, row) for a sheet or None)
#
# The original-1..6 sheets tile one design 6x2, so their cell is the same
# picture wherever it is cut; the mixed-* sheets hold six different designs, so
# their cell picks which one (mixed-5 (4, 0) is the red radial burst, mixed-6
# (2, 0) the red dome on white).
CROPS = {
    # 59-games-wall: the twelve 2:3 Steam capsules, one crop per tile - the two
    # rows hold no design twice
    "2x3-lake": ("wallpapers/lake.jpg", None),
    "2x3-original-1": ("wallpapers/original-1.jpg", (2, 0)),
    "2x3-mixed-5": ("wallpapers/mixed-5.jpg", (4, 0)),
    "2x3-original-3": ("wallpapers/original-3.jpg", (3, 0)),
    "2x3-city": ("wallpapers/city.jpg", None),
    "2x3-original-2": ("wallpapers/original-2.jpg", (1, 0)),
    "2x3-original-6": ("wallpapers/original-6.jpg", (4, 1)),
    "2x3-original-4": ("wallpapers/original-4.jpg", (2, 0)),
    "2x3-hdmi-sports": ("artwork/hdmi-sports.jpg", None),
    "2x3-mixed-6": ("wallpapers/mixed-6.jpg", (2, 0)),
    "2x3-original-5": ("wallpapers/original-5.jpg", (2, 0)),
    "2x3-hdmi-gaming": ("artwork/hdmi-gaming.jpg", None),
    # 54-podcast-shows' four show covers, and the same cover as 55's 300 px one
    "1x1-original-2": ("wallpapers/original-2.jpg", (1, 0)),
    "1x1-original-4": ("wallpapers/original-4.jpg", (2, 0)),
    "1x1-original-6": ("wallpapers/original-6.jpg", (4, 0)),
    "1x1-original-3": ("wallpapers/original-3.jpg", (5, 0)),
}

SHEET_TILES = (6, 2)


def centre_crop(image, width, height):
    """The largest centred region of the image with the given aspect ratio."""
    ratio = width / height
    w, h = image.size
    if w / h > ratio:
        crop_w, crop_h = round(h * ratio), h
    else:
        crop_w, crop_h = w, round(w / ratio)
    left = (w - crop_w) // 2
    top = (h - crop_h) // 2
    return image.crop((left, top, left + crop_w, top + crop_h))


def cell(image, col, row):
    w, h = image.size
    tile_w, tile_h = w / SHEET_TILES[0], h / SHEET_TILES[1]
    left, top = round(col * tile_w), round(row * tile_h)
    return image.crop((left, top, round(left + tile_w), round(top + tile_h)))


def main():
    for name, (tail, target) in CROPS.items():
        width, height = SLOTS[name.split("-")[0]]
        source = os.path.join(SOURCES, os.path.normpath(tail))
        image = Image.open(source).convert("RGB")
        if target is not None:
            image = cell(image, *target)
        out = centre_crop(image, width, height).resize((width, height), Image.LANCZOS)
        path = os.path.join(HERE, f"{name}.jpg")
        out.save(path, quality=88, optimize=True)
        print(f"{name}.jpg  {out.size[0]}x{out.size[1]}  <- {os.path.relpath(source, REPO)}  {os.path.getsize(path) // 1024} kB")


if __name__ == "__main__":
    main()
