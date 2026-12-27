"""The two retro packs, drawn cell by cell. `#` is the body, `o` a dark line inside it."""
import numpy as np
from PIL import Image
from scipy.ndimage import binary_dilation

import shapes as S

FINE = {
    "arrow": (["#", "##", "###", "####", "#####", "######", "#######", "########", "#########", "######", "### ##", "##  ##", "#    ##", "     ##", "      ##", "      ##"], (3, 2)),
    "hand": (["    ##", "    ##", "    ##", "    ##", "    ##o##", "    ##o##o##", "    ##o##o##o#", "    ##o##o##o##", "##  ##o##o##o##", "### ###########", " ##############", "  #############", "  #############", "   ############", "   ###########", "    ##########", "    ##########", "     ########", "     ########"], (4, 2)),
    "ibeam": (["#######", *["   #"] * 16, "#######"], (8, 3)),
}
CHUNKY = {
    "arrow": (["#", "##", "###", "####", "#####", "######", "#######", "#####", "## ##", "#   ##", "    ##"], (2, 1)),
    "hand": (["   ##", "   ##", "   ##", "   ##o##", "   ##o##o#", "## ##o##o##", "###########", " ##########", " ##########", "  ########", "  ########", "   ######"], (2, 1)),
    "ibeam": (["#####", *["  #"] * 9, "#####"], (5, 2)),
}


def _grid(rows, at, n):
    g = np.zeros((n, n), int)
    for j, r in enumerate(rows):
        for i, c in enumerate(r):
            g[at[1] + j, at[0] + i] = {"#": 1, "o": 2, " ": 0}[c]
    return g


def _arrows(kind, n):
    """Resize and move, from one arrow head and a straight or a stepped shaft."""
    m, long, head = n // 2 - (n == 16), 6 if n == 16 else 9, n // 8 if kind == "move" else n // 6 + 1
    g = np.zeros((n, n), int)
    y, x = np.mgrid[0:n, 0:n]
    u, v = x - m, y - m
    fat = 1 if n == 24 and kind != "move" else 0
    tall = (np.abs(v) <= long) & (np.abs(u) <= np.minimum(long - np.abs(v), head)) & (long - np.abs(v) <= head)
    tall |= (np.abs(u) <= fat) & (np.abs(v) <= long - 1)
    if kind == "resize_ns":
        g[tall] = 1
    elif kind == "resize_ew":
        g[tall.T] = 1
    elif kind == "move":
        g[tall | tall.T] = 1
    else:
        a = long - 1
        d = (u + a >= 0) & (v + a >= 0) & (u + v + 2 * a <= head + 1)
        d = d | d[::-1, ::-1] if n % 2 else d | ((a - u >= 0) & (a - v >= 0) & (2 * a - u - v <= head + 1))
        d |= (np.abs(u - v) <= 1) & (np.abs(u) <= a) & (np.abs(v) <= a)
        g[d if kind == "resize_nwse" else np.roll(d[:, ::-1], 1 if n % 2 == 0 and 2 * m == n else -1, 1)] = 1
    return g


def _glass(n, t):
    """An hourglass at `t` (0 to 1) of its round: the sand runs through, then it is turned over."""
    g = np.zeros((n, n), int)
    half, wide = (9, 6) if n == 24 else (6, 4)
    m = n // 2
    run = min(t / 0.8, 1.0)
    sand = np.zeros_like(g, bool)
    for j in range(-half, half + 1):
        w = wide if abs(j) >= half - 1 else max(0, round((abs(j) / (half - 1)) ** 0.8 * (wide - 1)))
        g[m + j, m - w : m + w + 1] = 1
        inner = w - (0 if n == 16 else 1)
        if abs(j) < half - 1 and inner >= 0:
            left, low = -(half - 2) * (1 - run), (half - 1) * (1 - run * 0.8)
            if (j < 0 and j >= left - 0.5 and run < 1) or (j > 0 and j >= low) or (0 <= run < 1 and j >= 0):
                k = inner if j < 0 or j >= low else 0
                sand[m + j, m - k : m + k + 1] = True
    g[[m - half, m + half], m - wide : m + wide + 1] = 3
    g[sand & (g == 1)] = 4
    turn = max(0.0, (t - 0.8) / 0.2)
    return (g, turn)


def _paint(g, n, tones, shadow):
    """The cells in colour: a dark edge, light from the upper left, a hard or a soft shadow."""
    edge, body, light, shade, sand, cap = [tuple(int(c[i : i + 2], 16) for i in (1, 3, 5)) for c in tones]
    on = g > 0
    out = np.zeros((n, n, 4), np.uint8)
    rim = binary_dilation(on, np.ones((3, 3)) if n == 16 else None) & ~on
    if shadow:
        whole = on | rim
        out[np.roll(np.roll(whole, 1, 0), 1, 1) & ~whole] = (0, 0, 0, shadow)
    out[rim | (g == 2)] = (*edge, 255)
    out[g == 1] = (*body, 255)
    up = lambda dy, dx: ~np.roll(np.roll(on, dy, 0), dx, 1)
    out[(g == 1) & (up(-1, 0) | up(0, -1))] = (*shade, 255)
    out[(g == 1) & (up(1, 0) | up(0, 1))] = (*light, 255)
    out[g == 3] = (*cap, 255)
    out[g == 4] = (*sand, 255)
    return out


STYLES = {
    "classic-2001": (24, FINE, ("#000000", "#ffffff", "#ffffff", "#ffffff", "#8a8f98", "#d4d8de"), 90),
    "pixel": (16, CHUNKY, ("#1a1c2c", "#41a6f6", "#9fe8ff", "#2f63d0", "#ffcd75", "#ef7d57"), 0),
}


def draw(name, kind, size, t=0.0):
    n, art, tones, shadow = STYLES[name]
    turn = 0.0
    if kind == "busy":
        g, turn = _glass(n, t)
    elif kind in art:
        g = _grid(*art[kind], n)
    else:
        g = _arrows(kind, n)
    px = Image.fromarray(_paint(g, n, tones, shadow), "RGBA")
    if turn > 0:
        px = px.rotate(-180 * turn, Image.NEAREST)
    return px.resize((size, size), Image.NEAREST)


def hot(name, kind):
    n, art, _, _ = STYLES[name]
    if kind in ("arrow", "hand"):
        rows, at = art[kind]
        x = (rows[0].index("#") + (0 if kind == "arrow" else 1) + at[0]) / n
        return x, at[1] / n
    g = _arrows(kind, n) if kind not in art and kind != "busy" else _glass(n, 0)[0] if kind == "busy" else _grid(*art[kind], n)
    ys, xs = np.nonzero(g)
    return (xs.min() + xs.max() + 1) / 2 / n, (ys.min() + ys.max() + 1) / 2 / n
