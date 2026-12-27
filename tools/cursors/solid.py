"""Turns a master shape into a solid for Blender: a slab with rounded edges, or a puffed-up body."""
import numpy as np
from scipy.ndimage import gaussian_filter, map_coordinates
from scipy.sparse import diags
from scipy.sparse.linalg import splu
from skimage.measure import marching_cubes
import flat
import shapes as S

M = 320          # samples across the sheet
U = 128.0 / M    # units a sample


def level(d):
    """The distance on the grid of the solid, without the stairs of the mask."""
    d = gaussian_filter(np.clip(d, -20, 60), 2.0)
    at = (np.arange(M) + 0.5) * U * S.K - 0.5
    y, x = np.meshgrid(at, at, indexing="ij")
    return map_coordinates(d, [y, x], order=1, mode="nearest")


def puffed(d, wide):
    """Height squared of a skin blown up over the shape; `wide` units from the edge it stops rising."""
    n = M * M
    inside = (d > 0).ravel()
    main = np.where(inside, 4 / U**2 + 1 / wide**2, 1.0)
    side = lambda k: np.where(inside, -1 / U**2, 0.0)
    a = diags([main, side(1)[:-1], side(1)[1:], side(M)[:-M], side(M)[M:]], [0, 1, -1, M, -M], shape=(n, n), format="csc")
    u = splu(a).solve(np.where(inside, 2.0, 0.0)).reshape(M, M)
    return np.where(d > 0, u, d * 4.0)


def creased(d, wide, gap):
    """The blown-up skin with a crease wherever `gap`, the distance to a line, is small."""
    return puffed(d, wide) * np.where(d > 0, 1 - 0.62 * np.exp(-((gap / 1.9) ** 2)), 1)


def wrapped(u, deg, off, half, lift):
    """A band of thread around a ball `u`: it lies `lift` above it and bends with it."""
    y, x = (np.mgrid[0:M, 0:M] + 0.5) * U
    x, y, c, q = x - S.MID[0], y - S.MID[1], np.cos(np.radians(deg)), np.sin(np.radians(deg))
    along, across = x * c + y * q, y * c - x * q
    side = 1 - ((across - off * (1 - (along / 40) ** 2)) / half) ** 2
    return np.where(side > 0, u * (1 + lift * np.clip(side, 0, 1) ** 0.5), np.maximum(side, -1) * 30)


def solid(d, body, gap=None):
    """Vertices, faces and normals. Body: ("slab", half height, edge radius), ("puff", flatness, reach)
    or ("wrap", flatness, reach, angle, offset, half width, lift)."""
    top = body[1] + 1.5
    if body[0] == "wrap":
        u = wrapped(puffed(d, body[2]) * body[1] ** 2, *body[3:])
        top = float(np.sqrt(u.max())) + 1.5
    if body[0] == "puff":
        u = gaussian_filter(puffed(d, body[2]) if gap is None else creased(d, body[2], gap), 0.8) * body[1] ** 2
        top = float(np.sqrt(u.max())) + 1.5
    z = np.arange(-np.ceil(top / U), np.ceil(top / U) + 1) * U
    if body[0] == "slab":
        h, r = body[1:3]
        qx, qz = (r - d)[..., None], (np.abs(z) - h + r)[None, None, :]
        f = r - np.hypot(np.maximum(qx, 0), np.maximum(qz, 0)) - np.minimum(np.maximum(qx, qz), 0)
    elif body[0] == "tube":
        f = body[1] - np.hypot(d[..., None], z[None, None, :])
    else:
        f = u[..., None] - z[None, None, :] ** 2
        f = f / np.maximum(np.sqrt(np.abs(u))[..., None] + np.abs(z)[None, None, :], 1.0)
    f = f.astype(np.float32)
    v, t, _, _ = marching_cubes(f, 0.0)
    g = np.stack(np.gradient(gaussian_filter(f, 0.7)), 0)
    n = -np.stack([map_coordinates(c, v.T, order=1) for c in g], -1)
    n /= np.maximum(np.linalg.norm(n, axis=1, keepdims=True), 1e-9)
    p = np.stack([(v[:, 1] + 0.5) * U - 64, 64 - (v[:, 0] + 0.5) * U, v[:, 2] * U + z[0]], -1)
    n = np.stack([n[:, 1], -n[:, 0], n[:, 2]], -1)
    a, b, c = p[t[:, 0]], p[t[:, 1]], p[t[:, 2]]
    out = np.einsum("ij,ij->i", np.cross(b - a, c - a), n[t[:, 0]]) < 0
    t[out] = t[out][:, ::-1]
    return p.astype(np.float32), t.astype(np.int32), n.astype(np.float32)


def one(job):
    """Writes one part of one state. `job`: path, mask, body, grow, lines to crease along."""
    path, mask, body, grow, creases = job
    gap = level(flat.apart(creases)) if creases else None
    p, t, n = solid(level(S.sdf(mask) + grow), body, gap)
    np.savez(path, p=p, t=t, n=n)
    return path
