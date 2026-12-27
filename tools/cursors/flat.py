"""Packs drawn in flat colour: a fill, a ring around it and a soft shadow below."""
import numpy as np
from PIL import Image
from scipy.ndimage import gaussian_filter, shift
import shapes as S


def cover(d, w=0.0):
    """Coverage of everything closer than `w` units to the shape."""
    return np.clip((d + w) * S.K + 0.5, 0, 1)


def down(a):
    s = a.reshape(S.OUT, S.SS, S.OUT, S.SS, -1).mean((1, 3))
    return s if a.ndim == 3 else s[..., 0]


def rgb(h):
    return np.array([int(h[i:i + 2], 16) for i in (1, 3, 5)], float) / 255


def ramp(stops, axis=(0, 1), lo=10, hi=112):
    """A gradient along `axis` between two places on the sheet."""
    y, x = np.mgrid[0:S.N, 0:S.N] / S.K
    a = np.array(axis, float) / np.hypot(*axis)
    t = np.clip((x * a[0] + y * a[1] - lo) / (hi - lo), 0, 1)
    at = np.linspace(0, 1, len(stops))
    c = np.array([rgb(s) for s in stops])
    return np.stack([np.interp(t, at, c[:, i]) for i in range(3)], -1)


class Sheet:
    """Premultiplied colour that layers are laid on."""

    def __init__(self):
        self.c, self.a = np.zeros((S.N, S.N, 3)), np.zeros((S.N, S.N))

    def lay(self, colour, cov):
        colour = rgb(colour) if isinstance(colour, str) else colour
        k = 1 - cov
        self.c = self.c * k[..., None] + colour * cov[..., None]
        self.a = self.a * k + cov
        return self

    def shadow(self, cov, soft, dy, dark, dx=0.0, colour="#000000"):
        s = gaussian_filter(cov, soft * S.K / 4, truncate=5) if soft else cov
        return self.lay(colour, S.moved(s, round(dy * S.K), round(dx * S.K)) * dark)

    def image(self):
        c, a = down(self.c), down(self.a)
        c = np.where(a[..., None] > 1e-4, c / np.maximum(a, 1e-4)[..., None], 0)
        px = np.concatenate([c, a[..., None]], -1)
        return Image.fromarray((np.clip(px, 0, 1) * 255 + 0.5).astype(np.uint8), "RGBA")


def apart(segs):
    """Units to the nearest of the lines."""
    y, x = np.mgrid[0:S.N, 0:S.N] / S.K
    best = np.full((S.N, S.N), 1e9)
    for (ax, ay), (bx, by) in segs:
        t = np.clip(((x - ax) * (bx - ax) + (y - ay) * (by - ay)) / ((bx - ax) ** 2 + (by - ay) ** 2), 0, 1)
        best = np.minimum(best, np.hypot(x - ax - t * (bx - ax), y - ay - t * (by - ay)))
    return best


def lines(segs, w):
    """Round strokes between points."""
    return np.clip((w / 2 - apart(segs)) * S.K + 0.5, 0, 1)


def draw(kind, look, mask=None):
    m, hot = S.shape(kind, look.get("pointer", "arrow")) if mask is None else mask
    d = S.sdf(m)
    w = look["ring"]
    s = Sheet()
    for soft, dy, dark in look.get("shadow", [(9, 4.0, 0.30), (2.5, 1.2, 0.22)]):
        s.shadow(cover(d, w), soft, dy, dark)
    s.lay(look["edge"], cover(d, w))
    f = look["fill"]
    s.lay(ramp(f) if isinstance(f, list) else f, cover(d))
    if kind == "hand" and look.get("line"):
        s.lay(look["line"], lines(S.hand_lines(), look.get("line_w", 3.4)) * cover(d, -2))
    if look.get("sheen"):
        s.lay("#ffffff", cover(d) * (1 - cover(d, -1.6)) * look["sheen"] * np.clip(1.3 - np.mgrid[0:S.N, 0:S.N][0] / S.N * 1.6, 0, 1))
    return s.image(), hot


LOOKS = {
    "default": dict(name="Default", fill=["#2c2c2f", "#070708"], edge="#ffffff", ring=5.6, line="#ffffff"),
    "macos-clean": dict(name="Clean", fill=["#ffffff", "#f1f2f5"], edge="#15171c", ring=4.0, line="#15171c"),
    "fluent": dict(name="Fluent", pointer="dart", fill=["#ffffff", "#eceef3"], edge="#2a2f3a", ring=2.4, line="#2a2f3a", line_w=2.6),
    "mono-dark": dict(name="Mono Dark", pointer="dart", fill=["#33353b", "#0c0d10"], edge="#ffffff", ring=5.0, line="#ffffff"),
    "sunrise": dict(name="Sunrise", pointer="dart", fill=["#ffc247", "#ff7a2f", "#ee3a3a"], edge="#ffffff", ring=5.4, line="#ffffff", sheen=0.5),
    "ocean": dict(name="Ocean", pointer="dart", fill=["#4fd0ff", "#1f8bff", "#0b52dc"], edge="#ffffff", ring=5.4, line="#ffffff", sheen=0.5),
}
