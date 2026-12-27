"""Shapes with more than one part: a cat's paw and a cartoon glove. Every part is a mask of its own."""
import numpy as np
import flat
import shapes as S


def _turn(mask, deg, scale=1.0, mid=S.MID, to=None):
    """A mask turned clockwise and scaled around `mid`, which then lies on `to`."""
    import cv2
    m = cv2.getRotationMatrix2D((mid[0] * S.K, mid[1] * S.K), -deg, scale)
    to = to or mid
    m[:, 2] += [(to[0] - mid[0]) * S.K, (to[1] - mid[1]) * S.K]
    return cv2.warpAffine(mask.astype(np.float32), m, (S.N, S.N), flags=cv2.INTER_LINEAR) > 0.5


def _disc(x, y, r, ry=None, lean=0.0):
    q = np.linspace(0, 2 * np.pi, 120)
    return S.turned([(x + r * np.cos(v), y + (ry or r) * np.sin(v)) for v in q], lean, (x, y))


TOES = [(41.5, 35.5, 10.5, -26), (55.6, 23.5, 11.0, -8), (72.4, 23.5, 11.0, 8), (86.5, 35.5, 10.5, 26)]


def paw(arm=112.0):
    """A paw that points up: the fur and the pads on it."""
    fur = S.fill(_disc(64, 47, 24, 21), S.capsule((64, 50), (64, arm), 17.5, 15.0), *[_disc(x, y, r, r * 1.12, a) for x, y, r, a in TOES])
    pads = S.fill(_disc(64, 48, 9.5, 8.5), _disc(55.5, 54, 7, 6.5, -20), _disc(72.5, 54, 7, 6.5, 20))
    pads = S.closed(pads, 8) | S.fill(*[_disc(x, y + 0.5, r * 0.5, r * 0.64, a) for x, y, r, a in TOES])
    return S.closed(fur, 2.5), pads


def cat(kind):
    fur, pads = paw(100 if kind == "hand" else 78)
    if kind == "hand":
        return {"fur": fur, "pads": pads}
    if kind == "arrow":
        fur, pads = [_turn(m, -42, 1.0, (64, 12), (31, 24)) for m in paw(106)]
        return {"fur": fur, "pads": pads}
    if kind.startswith("resize") or kind == "move":
        first = {"resize_ns": 0, "resize_ew": 90, "resize_nwse": -45, "resize_nesw": 45, "move": 0}[kind]
        way = [first, first + 180] if kind != "move" else [0, 90, 180, 270]
        size, far = (0.62, 47.0) if kind != "move" else (0.46, 49.0)
        out = {"fur": np.zeros((S.N, S.N), bool), "pads": np.zeros((S.N, S.N), bool)}
        for a in way:
            r = np.radians(a)
            to = (S.MID[0] + far * np.sin(r), S.MID[1] - far * np.cos(r))
            out["fur"] |= _turn(fur, a, size, (64, 12), to)
            out["pads"] |= _turn(pads, a, size, (64, 12), to)
        return out
    if kind == "ibeam":
        x, y = S.MID
        tail = S.shape("ibeam")[0]
        yy = np.mgrid[0:S.N, 0:S.N][0] / S.K - y
        return {"fur": tail, "ends": tail & (np.abs(yy) > 38)}
    thread = S.capsule((90, 92), (112, 96), 2.0)
    return {"ball": S.yarn(), "thread": S.fill(thread)}


def glove(kind):
    if kind not in ("arrow", "hand"):
        if kind != "busy":
            return {"white": S.shape(kind)[0]}
        x, y = S.MID
        dial = S.fill(_disc(x, y + 4, 35))
        knob = S.fill(S.capsule((x, y - 38), (x, y - 34), 5.5))
        marks = [((x + 26 * np.sin(a), y + 4 - 26 * np.cos(a)), (x + 28 * np.sin(a), y + 4 - 28 * np.cos(a))) for a in np.radians(range(0, 360, 30))]
        return {"white": dial, "gold": knob, "ink": flat.lines(marks, 3.0) > 0.5, "hand": flat.lines([((x, y + 10), (x, y - 17))], 5.0) > 0.5}
    white = S.hand()[0]
    cuff = S.fill(S.capsule((61, 107), (95, 107), 6.6))
    seams = [((a, 80), (b, 91)) for a, b in ((67, 68), (77, 77), (87, 86))]
    ink = flat.lines(S.hand_lines(), 2.6) + flat.lines(seams, 3.0) > 0.5
    out = {"white": white, "cuff": cuff, "ink": ink}
    if kind == "arrow":
        return {k: _turn(m, -40, 0.93, (51, 9), (26, 18)) for k, m in out.items()}
    return {k: _turn(m, 0, 0.98, (51, 9), (51, 9)) for k, m in out.items()}
