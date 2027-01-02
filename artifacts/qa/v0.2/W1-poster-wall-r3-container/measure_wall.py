#!/usr/bin/env python3
"""Measure the poster wall's card geometry from the container screenshots.

Reads the 1920x1080 Xvfb captures, finds each poster card's placeholder box
(the shell's blank-poster fill, exactly RGB(19,22,21)), and reports the card
size in pixels and in design units (the shell lays out a 1920x1080 design
space scaled into the window; the scale is measured from the content area).

Usage: python measure_wall.py 10-poster-wall.png 01-home-top.png 08-down.png
"""
import sys
from PIL import Image
import numpy as np

FILL = np.array([19, 22, 21])


def runs(vec, minlen):
    out, s = [], None
    for i, v in enumerate(vec):
        if v and s is None:
            s = i
        if not v and s is not None:
            out.append((s, i - 1, i - s))
            s = None
    if s is not None:
        out.append((s, len(vec) - 1, len(vec) - s))
    return [r for r in out if r[2] >= minlen]


def content_box(a):
    """The shell's window: everything not the pure-black margin around it."""
    nonblack = a.sum(axis=2) > 0
    ys = np.where(nonblack.any(axis=1))[0]
    xs = np.where(nonblack.any(axis=0))[0]
    return xs[0], xs[-1], ys[0], ys[-1]


def cards(path):
    im = Image.open(path).convert("RGB")
    a = np.asarray(im).astype(int)
    mask = np.abs(a - FILL).sum(axis=2) <= 3
    rows = runs(mask.mean(axis=1) > 0.25, 20)
    out = []
    for (y0, y1, h) in rows:
        band = mask[y0:y1 + 1, :]
        for (x0, x1, w) in runs(band.mean(axis=0) > 0.6, 30):
            out.append((x0, y0, x1, y1, w, h))
    return im.size, out, a


def main():
    wall = sys.argv[1]
    size, cs, a = cards(wall)
    cx0, cx1, cy0, cy1 = content_box(a)
    content_w = cx1 - cx0 + 1
    content_h = cy1 - cy0 + 1
    # The design space is 1920x1080; the shell's window is the content box.
    scale = content_w / 1920.0
    print(f"capture                 {size[0]}x{size[1]}")
    print(f"shell content area      x {cx0}..{cx1}  y {cy0}..{cy1}  ({content_w}x{content_h} px)")
    print(f"design scale            {scale:.4f}  (content {content_w} px / 1920 design units)")
    print(f"cards found             {len(cs)}")
    if not cs:
        return 1
    top = [c for c in cs if c[1] == cs[0][1]]
    top.sort()
    widths = sorted({c[4] for c in cs})
    heights = sorted({c[5] for c in cs})
    print(f"card width  (px)        {widths}   -> design units {[round(w / scale, 2) for w in widths]}")
    print(f"card height (px)        {heights}  -> design units {[round(h / scale, 2) for h in heights]}")
    for (x0, y0, x1, y1, w, h) in top:
        print(f"  row-0 card x={x0:4d}..{x1:<4d} w={w:3d}  h={h:3d}  h/w={h / w:.4f}  (2:3 = 1.5000)")
    gaps = [top[i + 1][0] - top[i][2] - 1 for i in range(len(top) - 1)]
    print(f"columns in a row        {len(top)}")
    print(f"column gaps (px)        {gaps}  -> design units {[round(g / scale, 1) for g in gaps]}")
    used = top[-1][2] - top[0][0] + 1
    print(f"grid width (px)         {used}  -> design units {round(used / scale, 1)}"
          f"   (1920 - 2*88 = 1744 usable)")
    print(f"heading top (y)         {cs[0][1]} px")
    return 0


if __name__ == "__main__":
    sys.exit(main())
