"""Packs that are drawn: flat colour, line, brush, clear glass and pixels."""
import numpy as np
from PIL import Image
from scipy.ndimage import gaussian_filter, map_coordinates, zoom

import flat
import shapes as S
from flat import Sheet, cover, lines, ramp

LOOKS = {
    "default": dict(fill=["#2c2c2f", "#070708"], edge="#ffffff", ring=5.6, line="#ffffff"),
    "macos-clean": dict(fill=["#ffffff", "#f1f2f5"], edge="#15171c", ring=4.2, line="#15171c"),
    "fluent": dict(pointer="dart", fill=["#ffffff", "#e9ecf2"], edge="#2a2f3a", ring=2.6, line="#2a2f3a", line_w=2.6),
    "mono-dark": dict(pointer="dart", fill=["#3a3d45", "#0c0d10"], edge="#ffffff", ring=5.0, line="#ffffff"),
    "sunrise": dict(pointer="dart", fill=["#ffc247", "#ff7a2f", "#ee3a3a"], edge="#ffffff", ring=5.4, line="#ffffff", sheen=0.5),
    "ocean": dict(pointer="dart", fill=["#4fd0ff", "#1f8bff", "#0b52dc"], edge="#ffffff", ring=5.4, line="#ffffff", sheen=0.5),
}


def ring_mask(kind, turn, pointer="arrow"):
    return S.ring(gap=80, turn=turn - 60)[0] if kind == "busy" else S.shape(kind, pointer)[0]


def plain(name, kind, turn=0.0):
    look = LOOKS[name]
    return flat.draw(kind, look, (ring_mask(kind, turn, look.get("pointer", "arrow")), None))[0]


def outline(kind, turn=0.0):
    """Only a line, with a light edge on both sides, so that what lies beneath can be seen."""
    d = S.sdf(ring_mask(kind, turn, "dart"))
    s = Sheet()
    line = 1 - cover(d, -1.6)
    s.shadow(cover(d, 6.4) * line, 7, 3.0, 0.28)
    s.lay("#ffffff", cover(d, 6.4) * line)
    s.lay("#ffffff", cover(d, -1.6) * 0.22)
    s.lay("#12141a", cover(d, 2.8) * line)
    return s.image()


def _noise(seed, cell, along=None):
    r = np.random.default_rng(seed)
    a = r.random((max(2, round(128 / cell[1])) + 3, max(2, round(128 / cell[0])) + 3))
    big = zoom(a, (S.N / (a.shape[0] - 3), S.N / (a.shape[1] - 3)), order=3)[: S.N, : S.N]
    if along is not None:
        y, x = np.mgrid[0 : S.N, 0 : S.N] - S.N / 2
        c, q = np.cos(np.radians(along)), np.sin(np.radians(along))
        big = map_coordinates(big, [(-x * q + y * c) + S.N / 2, (x * c + y * q) + S.N / 2], order=1, mode="reflect")
    return big * 2 - 1


BRUSH = {"arrow": 62, "hand": 80, "ibeam": 90, "resize_ns": 90, "resize_ew": 0, "resize_nwse": 45, "resize_nesw": -45, "move": 30, "busy": 20}


def ink(kind, turn=0.0):
    """A brush on a torn strip of white paper, which keeps it readable on dark pictures."""
    way = BRUSH[kind] + turn
    spot = lambda seed, cell: _noise(seed, (cell, cell), turn or None)
    d = S.sdf(ring_mask(kind, turn)) + spot(3, 9) * 1.0 + spot(4, 2.4) * 0.28
    hair = _noise(5, (46, 1.15), way) * 0.6 + _noise(6, (30, 0.7), way) * 0.4
    dry = np.clip((hair - 0.30) * 7, 0, 1) * np.clip(_noise(7, (34, 26), turn or None) * 1.8 + 0.25, 0, 1)
    s = Sheet()
    paper = cover(d + spot(8, 9) * 0.6, 5.0)
    s.shadow(paper, 7, 3.2, 0.32).lay("#fffdf8", paper)
    s.lay("#101013", cover(d + hair * 0.5, 0.8) * (1 - 0.72 * dry))
    if kind == "hand":
        s.lay("#fffdf8", lines(S.hand_lines(), 2.8) * np.clip(0.8 + hair, 0, 1))
    return s.image()


def _lens(d, y, x, clear=0.20):
    """A flat piece of clear glass, lit from the upper left. It has no shadow of its own: whatever is
    not empty here bends the picture beneath it."""
    s = Sheet()
    body = cover(d)
    gy, gx = np.gradient(gaussian_filter(d, 3))
    n = np.hypot(gx, gy) + 1e-6
    lit = (gx * 0.55 + gy * 0.83) / n
    s.lay("#ffffff", body * (clear + 0.10 * np.clip(1 - y / 110, 0, 1)))
    s.lay("#0b1a33", body * np.exp(-np.maximum(d, 0) / 3.6) * 0.26 * (0.65 - 0.35 * lit))
    s.lay("#ffffff", body * np.exp(-((d - 1.5) / 0.95) ** 2) * np.clip(0.42 + 0.62 * lit, 0.16, 1))
    s.lay("#ffffff", body * np.exp(-((d - 5.0) / 2.6) ** 2) * np.clip(lit - 0.35, 0, 1) * 0.55)
    return s


def _heads(deg, out=37.0, wide=6.0):
    """The two arrow heads of a resize pill, as lines."""
    mx, my = S.MID
    c, q = np.cos(np.radians(deg)), np.sin(np.radians(deg))
    to = lambda u, v: (mx + u * c - v * q, my + u * q + v * c)
    return [(to(e * (out - wide), wide * side), to(e * out, 0)) for e in (-1, 1) for side in (-1, 1)]


CRYSTAL_MARKS = {
    "ibeam": [((64, 49), (64, 75))],
    "resize_ns": _heads(90), "resize_ew": _heads(0), "resize_nwse": _heads(45), "resize_nesw": _heads(-45),
    "move": _heads(0, 22, 5) + _heads(90, 22, 5),
}


def crystal(kind, turn=0.0):
    """Clear glass for the pack whose sprites bend the picture beneath them."""
    y, x = np.mgrid[0 : S.N, 0 : S.N] / S.K
    mx, my = S.MID
    disc = lambda r, dx=0, dy=0: r - np.hypot(x - mx - dx, y - my - dy)

    def pill(long, r, deg):
        a = np.radians(deg)
        u, v = (x - mx) * np.cos(a) + (y - my) * np.sin(a), -(x - mx) * np.sin(a) + (y - my) * np.cos(a)
        return r - np.hypot(np.maximum(np.abs(u) - long, 0), v)

    if kind == "busy":
        s = _lens(np.minimum(disc(44), -disc(27)), y, x)
        a = (np.degrees(np.arctan2(y - my, x - mx)) - turn + 90) % 360
        tail = np.clip(1 - (360 - a) / 230, 0, 1) ** 1.6
        arc = np.clip((5.2 - np.abs(np.hypot(x - mx, y - my) - 35.5)) * S.K + 0.5, 0, 1)
        q = np.radians(turn - 90)
        head = np.clip((5.2 - np.hypot(x - mx - 35.5 * np.cos(q), y - my - 35.5 * np.sin(q))) * S.K + 0.5, 0, 1)
        return s.lay("#ffffff", np.maximum(arc * tail, head) * 0.95).image()
    d = {
        "arrow": lambda: disc(46), "hand": lambda: disc(52), "ibeam": lambda: pill(24, 21, 0),
        "resize_ns": lambda: pill(35, 13, 90), "resize_ew": lambda: pill(35, 13, 0), "resize_nwse": lambda: pill(35, 13, 45), "resize_nesw": lambda: pill(35, 13, -45),
        "move": lambda: np.maximum.reduce([disc(32)] + [disc(6.5, 47 * a, 47 * b) for a, b in ((0, 1), (0, -1), (1, 0), (-1, 0))]),
    }[kind]()
    s = _lens(d, y, x)
    marks = CRYSTAL_MARKS.get(kind, [])
    if kind == "hand":
        near = np.abs(np.hypot(x - mx, y - my) - 37) - 1.8
    elif kind == "arrow":
        near = np.hypot(x - mx, y - my) - 4.2
    else:
        near = -S.sdf(lines(marks, 4.2) > 0.5)
    s.lay("#0b1a33", np.clip(1 - (near + 0.2) / 2.2, 0, 1) * 0.30)
    return s.lay("#ffffff", np.clip(0.5 - near * S.K, 0, 1)).image()

