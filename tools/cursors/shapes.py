"""The master shapes every cursor pack is made from, on a sheet of 128 by 128 units.

A shape is a coverage mask at SS samples per output pixel, so an outline, a rounding or a shadow can be
measured from it exactly. All packs share these, which is what keeps their sizes and weights alike."""
import math
import numpy as np
from PIL import Image, ImageDraw
from scipy.ndimage import distance_transform_edt

OUT = 384
SS = 4
N = OUT * SS
K = N / 128.0
WORKERS = 5
KINDS = ["arrow", "ibeam", "hand", "resize_ns", "resize_ew", "resize_nwse", "resize_nesw", "move", "busy"]
MID = (64.0, 62.0)


def rounded(pts, radii):
    """The outline of a polygon with a radius at every corner."""
    out, n = [], len(pts)
    for i, (p, r) in enumerate(zip(pts, radii)):
        p, a, b = np.array(p, float), np.array(pts[i - 1], float), np.array(pts[(i + 1) % n], float)
        u, v = a - p, b - p
        lu, lv = np.linalg.norm(u), np.linalg.norm(v)
        u, v = u / lu, v / lv
        half = math.acos(np.clip(u @ v, -1, 1)) / 2
        cut = min(r / math.tan(half), lu * 0.49, lv * 0.49) if r else 0
        if cut < 1e-3:
            out.append(tuple(p))
            continue
        r = cut * math.tan(half)
        mid = p + (u + v) / np.linalg.norm(u + v) * (r / math.sin(half))
        s, e = p + u * cut - mid, p + v * cut - mid
        a0, a1 = math.atan2(s[1], s[0]), math.atan2(e[1], e[0])
        d = (a1 - a0 + math.pi) % (2 * math.pi) - math.pi
        out += [tuple(mid + r * np.array([math.cos(a0 + d * t), math.sin(a0 + d * t)])) for t in np.linspace(0, 1, 24)]
    return out


def turned(pts, deg, mid=MID):
    c, s = math.cos(math.radians(deg)), math.sin(math.radians(deg))
    return [((x - mid[0]) * c - (y - mid[1]) * s + mid[0], (x - mid[0]) * s + (y - mid[1]) * c + mid[1]) for x, y in pts]


def fill(*polys):
    im = Image.new("L", (N, N), 0)
    d = ImageDraw.Draw(im)
    for p in polys:
        d.polygon([(x * K - 0.5, y * K - 0.5) for x, y in p], fill=255)
    return np.asarray(im) > 127


def capsule(a, b, ra, rb=None):
    """A finger: two circles and all that lies between them."""
    rb = ra if rb is None else rb
    (ax, ay), (bx, by) = a, b
    L = math.hypot(bx - ax, by - ay)
    t = math.atan2(by - ay, bx - ax)
    o = math.acos(max(-1, min(1, (ra - rb) / L)))
    arc = lambda c, r, s, e: [(c[0] + r * math.cos(q), c[1] + r * math.sin(q)) for q in np.linspace(s, e, 40)]
    return arc(a, ra, t + o, t + 2 * math.pi - o) + arc(b, rb, t - o, t + o)


def sdf(mask):
    """Units to the edge, positive inside."""
    return ((distance_transform_edt(mask) - distance_transform_edt(~mask)) - np.where(mask, 0.5, -0.5)) / K


# --- the shapes -------------------------------------------------------------------------------

TIP = (23.0, 13.0)


def arrow():
    s = 78 / 16.4
    pts = [(0, 0), (0, 16.4), (3.85, 12.75), (6.6, 19.25), (9.4, 18.05), (6.7, 11.65), (11.75, 11.65)]
    return fill(rounded([(TIP[0] + x * s, TIP[1] + y * s) for x, y in pts], [2.6, 3.4, 2, 3.2, 3.2, 2, 3.4])), TIP


def dart(lean=9.0, open_=56.0, long=99.0, deep=0.58):
    at = lambda deg, l: (20 + l * math.sin(math.radians(deg)), 13 + l * math.cos(math.radians(deg)))
    pts = [(20, 13), at(lean, long), at(lean + open_ / 2, long * deep), at(lean + open_, long)]
    return fill(rounded(pts, [5, 7, 5, 7])), (21.2, 14.6)


# Fingers of the pointing hand: x, top, radius. The first one points.
FINGERS = [(51.0, 9.0, 9.0), (69.0, 38.0, 8.8), (85.6, 42.0, 8.3), (100.8, 48.5, 7.5)]


def moved(a, down, right=0):
    """`a` shifted, with nothing coming in from the other side."""
    out = np.zeros_like(a)
    out[down:, right:] = a[: a.shape[0] - down, : a.shape[1] - right]
    return out


def hull(pts):
    import cv2
    return [tuple(p) for p in cv2.convexHull(np.array(pts, np.float32))[:, 0]]


def closed(mask, r):
    """Fills the inner corners with a radius of `r`."""
    out = distance_transform_edt(~mask) <= r * K
    return distance_transform_edt(out) > r * K


def opened(mask, r):
    """Rounds the outer corners with a radius of `r`."""
    out = distance_transform_edt(mask) > r * K
    return distance_transform_edt(~out) <= r * K


SMALLER = 0.93


def _hand(p):
    return 51 + (p[0] - 51) * SMALLER, 9 + (p[1] - 9) * SMALLER


def hand():
    long = [capsule((x, top + r), (x, 80), r) for x, top, r in FINGERS]
    palm = rounded([(42, 60), (108.3, 60), (108.3, 84), (101, 115), (60, 115), (42, 96)], [2, 2, 34, 9, 12, 20])
    thumb = capsule((28.6, 69.5), (54, 96), 8.2, 15)
    low = hull(capsule((36, 77), (54, 96), 10, 15) + [p for p in palm if p[1] > 78])
    to = lambda *all_: fill(*[[_hand(q) for q in p] for p in all_])
    return closed(closed(to(palm, thumb) | opened(to(low), 13), 5) | to(*long), 1.2), (51.0, 9.0)


def hand_lines():
    """Where the curled fingers part."""
    return [(_hand(a), _hand(b)) for a, b in (((60.2, 45), (60.2, 70)), ((77.4, 46), (77.4, 72)), ((93.4, 51), (93.4, 74)))]


def ibeam():
    x, y = MID
    h, w, t = 47.0, 14.0, 3.4
    half = [(x - w, y - h), (x + w, y - h), (x + w, y - h + 2 * t), (x + t, y - h + 2 * t), (x + t, y), (x - t, y),
            (x - t, y - h + 2 * t), (x - w, y - h + 2 * t)]
    half = rounded(half, [t, t, t, 5, 0, 0, 5, t])
    return fill(half, turned(half, 180)), MID


def resize(deg):
    x, y = MID
    L, w, head, t = 47.0, 21.5, 23.0, 5.2
    pts = [(x, y - L), (x + w, y - L + head), (x + t, y - L + head), (x + t, y + L - head), (x + w, y + L - head),
           (x, y + L), (x - w, y + L - head), (x - t, y + L - head), (x - t, y - L + head), (x - w, y - L + head)]
    r = [2.2, 2.4, 2, 2, 2.4, 2.2, 2.4, 2, 2, 2.4]
    return fill(turned(rounded(pts, r), deg)), MID


def move():
    x, y = MID
    L, w, head, t = 50.0, 17.5, 19.0, 4.8
    arm = [(x - t, y), (x - t, y - L + head), (x - w, y - L + head), (x, y - L), (x + w, y - L + head), (x + t, y - L + head), (x + t, y)]
    arm = rounded(arm, [0, 2, 2.2, 2.2, 2.2, 2, 0])
    return fill(*[turned(arm, a) for a in (0, 90, 180, 270)]), MID


def ring(turn=0.0, gap=0.0, r=36.0, t=7.0):
    """A ring, or an arc of it with round ends when `gap` degrees are left out."""
    x, y = MID
    if not gap:
        a = [(x + (r + t) * math.cos(q), y + (r + t) * math.sin(q)) for q in np.linspace(0, 2 * math.pi, 240)]
        b = [(x + (r - t) * math.cos(q), y + (r - t) * math.sin(q)) for q in np.linspace(0, 2 * math.pi, 240)]
        return fill(a) & ~fill(b), MID
    q = np.radians(np.linspace(turn + gap / 2, turn + 360 - gap / 2, 240))
    out = [(x + (r + t) * math.cos(v), y + (r + t) * math.sin(v)) for v in q]
    back = [(x + (r - t) * math.cos(v), y + (r - t) * math.sin(v)) for v in q[::-1]]
    ends = [capsule((x + r * math.cos(v), y + r * math.sin(v)), (x + r * math.cos(v) + 0.01, y + r * math.sin(v)), t) for v in (q[0], q[-1])]
    return fill(out + back, *ends), MID


def yarn():
    x, y = MID
    q = np.linspace(0, 2 * math.pi, 300)
    return fill([(x + 37 * math.cos(v), y + 37 * math.sin(v)) for v in q])


def shape(kind, pointer="arrow"):
    return {
        "arrow": arrow if pointer == "arrow" else dart,
        "hand": hand,
        "ibeam": ibeam,
        "resize_ns": lambda: resize(0),
        "resize_ew": lambda: resize(90),
        "resize_nwse": lambda: resize(-45),
        "resize_nesw": lambda: resize(45),
        "move": move,
        "busy": lambda: ring(gap=80, turn=-60),
    }[kind]()
