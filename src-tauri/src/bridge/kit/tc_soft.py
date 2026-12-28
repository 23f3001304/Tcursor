# Soft things: cushions, socks, bags, knitting and wool. A soft body is a flat outline that is blown up a little.
import math
import random

import bpy
import numpy as np
from mathutils import Vector, geometry, noise

from tc_matter import mat, shaded
from tc_shape import ball, dress, flowing, group, link, solid_copy, tube


def knit(colour="#8d9196", stitch=0.45, along=0.0, worn=0.3, fuzz=1.0):
    """Knitted wool. A stitch is `stitch` wide; the rows run along x and `along` turns them, in degrees."""
    m, n, b = mat("knit")
    o = n.obj((1 / stitch, 1 / (stitch * 0.78), 1 / stitch), (0, 0, math.radians(along)))
    soft = n.add("ShaderNodeVectorMath", {"operation": "SUBTRACT"}, _0=n.add("ShaderNodeTexNoise", Vector=o, Scale=0.35, Detail=3).outputs[1], _1=(0.5, 0.5, 0.5)).outputs[0]
    o = n.add("ShaderNodeVectorMath", {"operation": "MULTIPLY_ADD"}, _0=soft, _1=(0.5, 0.5, 0), _2=o).outputs[0]
    p = n.add("ShaderNodeSeparateXYZ", _0=o)
    side = n.math("PINGPONG", p.outputs[0], 0.5)
    leg = n.math("MULTIPLY", side, 2.0)
    way = n.math("FRACT", n.math("ADD", p.outputs[1], n.math("MULTIPLY", leg, 0.95)))
    across = n.math("SINE", n.math("MULTIPLY", way, math.pi))
    wide = n.math("SQRT", n.math("SINE", n.math("MULTIPLY", leg, math.pi)))
    strand = n.math("MULTIPLY", n.math("POWER", across, 0.6), wide)
    twist = n.math("SINE", n.math("ADD", n.math("MULTIPLY", way, 13.0), n.math("MULTIPLY", leg, 21.0)))
    hairs = n.noise(o, 9.0, 5, 0.75)
    h = n.math("ADD", n.math("ADD", strand, n.math("MULTIPLY", twist, 0.07)), n.math("MULTIPLY", hairs, 0.16))
    tone = n.mix(n.map(strand, 0.1, 0.95), shaded(colour, 0.32), colour)
    tone = n.mix(n.map(n.noise(o, 0.22, 6, 0.7), 0.42, 0.7, 0, 0.6 * worn), tone, shaded(colour, 1.5))
    n.put(b, "Base Color", n.mix(n.map(hairs, 0.55, 0.75, 0, 0.35), tone, shaded(colour, 1.35)))
    n.put(b, "Roughness", 0.95)
    n.put(b, "Specular IOR Level", 0.2)
    n.put(b, "Sheen Weight", 0.35)
    n.put(b, "Sheen Roughness", 0.5)
    out = next(x for x in m.node_tree.nodes if x.type == "OUTPUT_MATERIAL")
    n.put(out, "Displacement", n.add("ShaderNodeDisplacement", Height=h, Midlevel=0.0, Scale=stitch * 0.34).outputs[0])
    m.displacement_method = "BOTH"
    m["fine"], m["fuzz"], m["fur"] = stitch / 7, fuzz * 160 / max(stitch, 0.1) ** 2 * 0.2, shaded(colour, 1.3)
    return m


def yarn(colour="#d99a2b", fuzz=1.0):
    """Wool as a thread, for tube() and wound()."""
    m, n, b = mat("yarn")
    o = n.obj()
    lines = n.noise(o, 16.0, 6, 0.8, 1.2)
    n.put(b, "Base Color", n.mix(n.map(lines, 0.3, 0.7), shaded(colour, 0.5), shaded(colour, 1.15)))
    n.put(b, "Roughness", 0.95)
    n.put(b, "Specular IOR Level", 0.2)
    n.put(b, "Sheen Weight", 0.4)
    n.put(b, "Normal", n.bump(lines, 0.9, 0.05))
    m["fuzz"], m["fur"] = fuzz * 90, shaded(colour, 1.25)
    return m


def fur(o, much, long, colour, seed=1):
    """Loose fibres on a thing, `much` on every square centimetre."""
    me = o.data
    me.calc_loop_triangles()
    tri = np.array([t.vertices[:] for t in me.loop_triangles])
    co = np.array([v.co[:] for v in me.vertices])
    no = np.array([v.normal[:] for v in me.vertices])
    rnd = np.random.default_rng(seed)
    a, b, c = co[tri[:, 0]], co[tri[:, 1]], co[tri[:, 2]]
    area = np.linalg.norm(np.cross(b - a, c - a), axis=1) / 2
    n = int(min(120000, much * area.sum()))
    if n < 1:
        return o
    t = rnd.choice(len(tri), n, p=area / area.sum())
    u, v = rnd.random((2, n))
    u, v = np.where(u + v > 1, 1 - u, u), np.where(u + v > 1, 1 - v, v)
    w = 1 - u - v
    at = a[t] * w[:, None] + b[t] * u[:, None] + c[t] * v[:, None]
    up = no[tri[t, 0]]
    lean = rnd.normal(size=(n, 3))
    flat = lean - up * (lean * up).sum(1)[:, None]
    far = long * rnd.uniform(0.3, 1.0, (n, 1))
    bend = rnd.normal(size=(n, 3)) * 0.5
    pts = np.stack([at - up * long * 0.2, at + (up * 0.5 + flat * 0.5) * far * 0.6, at + (up * 0.7 + flat * 0.9 + bend) * far], 1)
    hair = bpy.data.hair_curves.new("fur")
    hair.add_curves([3] * n)
    hair.position_data.foreach_set("vector", pts.reshape(-1).astype(np.float32))
    thin = np.tile(np.array([0.0045, 0.0035, 0.001], dtype=np.float32), n)
    (hair.attributes.get("radius") or hair.attributes.new("radius", "FLOAT", "POINT")).data.foreach_set("value", thin)
    m, k, s = mat("fur")
    k.put(s, "Base Color", colour)
    k.put(s, "Roughness", 0.8)
    hair.materials.append(m)
    f = link(bpy.data.objects.new("fur", hair))
    f.parent = o
    return o


def _far(ps, rings):
    """How far every point is from the nearest edge."""
    out = np.full(len(ps), 1e9)
    for ring in rings:
        a = np.array(ring, float)
        d = np.roll(a, -1, 0) - a
        for i in range(0, len(ps), 4000):
            q = ps[i : i + 4000, None, :] - a[None]
            t = np.clip((q * d).sum(2) / np.maximum((d * d).sum(1), 1e-12), 0, 1)
            out[i : i + 4000] = np.minimum(out[i : i + 4000], np.linalg.norm(q - d * t[..., None], axis=2).min(1))
    return out


def _within(ps, ring):
    a = np.array(ring, float)
    b, inside = np.roll(a, -1, 0), np.zeros(len(ps), bool)
    for (x1, y1), (x2, y2) in zip(a, b):
        if y1 != y2:
            cross = (y1 > ps[:, 1]) != (y2 > ps[:, 1])
            inside ^= cross & (ps[:, 0] < (x2 - x1) * (ps[:, 1] - y1) / (y2 - y1) + x1)
    return inside


def _even(ring, step):
    """The outline with points in even steps."""
    a = [Vector(p) for p in ring]
    out = []
    for p, q in zip(a, a[1:] + a[:1]):
        n = max(1, round((q - p).length / step))
        out += [p.lerp(q, i / n)[:] for i in range(n)]
    return out


def cushion(outline, thick, m=None, at=(0, 0, 0), holes=(), edge=None, lumps=0.25, over=None, fine=None, seed=1):
    """A soft body on z = at[2]: a sock, a cushion, a bag, a leaf. `edge` is how far the roundness goes in; `lumps` 0 is
    tight. `over(x, y)` gives the height of something that lies under it. A few points are enough: the outline flows."""
    m = m or knit()
    outline = flowing(outline) if len(outline) < 40 else outline
    step = fine or max(m.get("fine", 0.18), 0.03)
    size = np.ptp(np.array(outline, float), axis=0)
    step = max(step, math.sqrt(size[0] * size[1] / 90000))
    rings = [_even(r, step) for r in (outline, *holes)]
    lo, hi = np.array(outline, float).min(0), np.array(outline, float).max(0)
    gx, gy = np.meshgrid(np.arange(lo[0], hi[0], step), np.arange(lo[1], hi[1], step * 0.866))
    gx[1::2] += step / 2
    ps = np.stack([gx.ravel(), gy.ravel()], 1)
    keep = _within(ps, outline)
    for h in holes:
        keep &= ~_within(ps, h)
    ps = ps[keep]
    ps = ps[_far(ps, rings) > step * 0.55]
    pts, lines, k = [], [], 0
    for r in rings:
        pts += r
        lines += [(k + i, k + (i + 1) % len(r)) for i in range(len(r))]
        k += len(r)
    pts += ps.tolist()
    flat, _, faces, *_ = geometry.delaunay_2d_cdt([Vector(p) for p in pts], lines, [], 1, 1e-5)
    flat = np.array([p[:] for p in flat])
    faces = np.array([f[:] for f in faces if len(f) == 3])
    mid = flat[faces].mean(1)
    ok = _within(mid, outline)
    for h in holes:
        ok &= ~_within(mid, h)
    faces = faces[ok]
    d = _far(flat, rings)
    edge = min(edge or thick * 1.1, d.max())
    high = np.sqrt(np.clip(1 - (1 - np.clip(d / edge, 0, 1)) ** 2, 0, 1)) * thick / 2
    wave = np.array([noise.noise((x * 0.22 + seed * 7.1, y * 0.22, 0.3)) + 0.4 * noise.noise((x * 0.7, y * 0.7 + seed, 1.7)) for x, y in flat])
    top = high * (1 + lumps * 1.6 * wave)
    rim = d < 1e-4
    base = np.array([over(x, y) for x, y in flat]) if over else 0.0
    n = len(flat)
    up = np.column_stack([flat, base + thick / 2 + top])
    down = np.column_stack([flat, base + np.maximum(thick / 2 - high, 0)])
    down[rim] = up[rim]
    me = bpy.data.meshes.new("cushion")
    me.from_pydata(np.vstack([up, down]).tolist(), [], np.vstack([faces, faces[:, ::-1] + n]).tolist())
    o = link(bpy.data.objects.new("cushion", me))
    md = o.modifiers.new("weld", "WELD")
    md.merge_threshold = 1e-4
    o = dress(solid_copy(o), m, 180)
    if m.get("fuzz"):
        fur(o, m["fuzz"], 0.22, m["fur"], seed)
    o.location = at
    return o


def wound(r, thick=0.16, m=None, at=(0, 0, 0), seed=3):
    """A ball of wool. `at` is where it lies."""
    rnd, m = random.Random(seed), m or yarn()
    side, layers, all_ = max(3, int(r * 0.42 / thick)), 15, []
    for i in range(layers):
        axis = Vector([rnd.gauss(0, 1) for _ in range(3)]).normalized()
        a = axis.orthogonal().normalized()
        b, far, pts = axis.cross(a), r - thick * (1 + 0.9 * (layers - 1 - i) / 4), []
        for k in range((2 * side + 1) * 28):
            turn = 2 * math.pi * k / 28
            off = (k / 28 - side - 0.5) * thick * 1.95 + rnd.uniform(-0.12, 0.12) * thick
            out = math.sqrt(max(far * far - off * off, 0.01))
            pts.append(((a * math.cos(turn) + b * math.sin(turn)) * out + axis * off)[:])
        all_.append(tube(pts, thick, m))
    core = ball(r - thick * 3, m)
    if m.get("fuzz"):
        for o in all_[-6:]:
            fur(o, m["fuzz"] * 0.25, thick * 1.3, m["fur"], seed)
    whole = group(core, *all_)
    whole.location = (at[0], at[1], at[2] + r)
    return whole
