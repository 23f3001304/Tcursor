# Shapes with soft edges. What is made here lies ready in the scene and is given back as an object.
import math
import os

import bpy
from mathutils import Matrix, Vector

from tc_matter import printed

HERE = os.path.dirname(os.path.abspath(__file__))
FONTS = {"plain": "tcursor.ttf", "sign": "bahnschrift.ttf", "typed": "consola.ttf", "book": "georgia.ttf"}


def link(o):
    bpy.context.scene.collection.objects.link(o)
    return o


def solid_copy(o):
    """The object as a plain mesh with everything applied; the old one goes."""
    dg = bpy.context.evaluated_depsgraph_get()
    dg.update()
    n = bpy.data.objects.new(o.name, bpy.data.meshes.new_from_object(o.evaluated_get(dg)))
    n.data.transform(o.matrix_world)
    n.data.materials.clear()
    bpy.data.objects.remove(o)
    return link(n)


def dress(o, m, angle=35):
    """Gives it its material and smooth faces, with edges where they bend by more than `angle`."""
    if m is not None:
        o.data.materials.clear()
        o.data.materials.append(m)
    if hasattr(o.data, "shade_smooth"):
        o.data.shade_smooth()
        if hasattr(o.data, "set_sharp_from_angle"):
            o.data.set_sharp_from_angle(angle=math.radians(angle))
    return o


# Outlines: lists of (x, y), counted against the clock.
def arc(c, r, a, b, n=24):
    return [(c[0] + r * math.cos(math.radians(a + (b - a) * i / n)), c[1] + r * math.sin(math.radians(a + (b - a) * i / n))) for i in range(n + 1)]


def disc(r, c=(0, 0), n=96):
    return arc(c, r, 0, 360 - 360 / n, n - 1)


def rounded(w, h, r=0.5, c=(0, 0), n=12):
    r = max(1e-4, min(r, w / 2 - 1e-4, h / 2 - 1e-4))
    p = []
    for x, y, a in ((w / 2 - r, h / 2 - r, 0), (r - w / 2, h / 2 - r, 90), (r - w / 2, r - h / 2, 180), (w / 2 - r, r - h / 2, 270)):
        p += arc((c[0] + x, c[1] + y), r, a, a + 90, n)
    return p


def plate(outline, thick, m=None, at=(0, 0, 0), bevel=None, holes=(), angle=40):
    """A flat outline with thickness that lies on z = at[2]. `holes` are outlines too."""
    bevel = min(thick * 0.45, thick * 0.2 if bevel is None else bevel)
    cu = bpy.data.curves.new("plate", "CURVE")
    cu.dimensions, cu.fill_mode = "2D", "BOTH"
    for ring in (outline, *[h[::-1] for h in holes]):
        s = cu.splines.new("POLY")
        s.points.add(len(ring) - 1)
        for p, (x, y) in zip(s.points, ring):
            p.co = (x, y, 0, 1)
        s.use_cyclic_u = True
    cu.extrude, cu.bevel_depth, cu.bevel_resolution, cu.offset = thick / 2 - bevel, bevel, 4, -bevel
    o = link(bpy.data.objects.new("plate", cu))
    o.location = (0, 0, thick / 2)
    o = dress(solid_copy(o), m, angle)
    o.location = at
    return o


def box(size, m=None, at=(0, 0, 0), bevel=0.06):
    """`at` is the middle of its foot."""
    bpy.ops.mesh.primitive_cube_add(size=1)
    o = bpy.context.object
    o.data.transform(Matrix.Translation((0, 0, size[2] / 2)) @ Matrix.Diagonal((*size, 1)))
    md = o.modifiers.new("bevel", "BEVEL")
    md.width, md.segments = min(bevel, min(size) * 0.45), 5
    o = dress(solid_copy(o), m, 50)
    o.location = at
    return o


def sheet(w, h, m=None, at=(0, 0, 0), fine=2):
    """A flat piece without thickness that a picture fits on: paper, a screen, a table."""
    bpy.ops.mesh.primitive_grid_add(x_subdivisions=fine, y_subdivisions=fine, size=1)
    o = bpy.context.object
    o.data.transform(Matrix.Diagonal((w, h, 1, 1)))
    dress(o, m)
    o.location = at
    return o


def picture(file, w, h, r=0.0, at=(0, 0, 0), thick=0.01, rough=0.6, shine=0.0):
    """A picture from IN with round corners: the screen of a phone, a label, a photo, a card."""
    o = plate(rounded(w, h, max(r, 0.001)), thick, printed(file, rough, shine), (0, 0, 0), bevel=thick * 0.2)
    to = o.data.uv_layers.new(name="flat") if not o.data.uv_layers else o.data.uv_layers[0]
    for l in o.data.loops:
        p = o.data.vertices[l.vertex_index].co
        to.data[l.index].uv = (p.x / w + 0.5, p.y / h + 0.5)
    o.location = at
    return o


def ground(m, at=0.0, size=4000):
    return sheet(size, size, m, (0, 0, at))


def through(way, fine=10):
    """A soft curve from the second to the last but one of these points; the outer two only say where it comes from."""
    out = []
    for p0, p1, p2, p3 in zip(way, way[1:], way[2:], way[3:]):
        t1 = (p1 - p0).length ** 0.5
        t2 = t1 + (p2 - p1).length ** 0.5
        t3 = t2 + (p3 - p2).length ** 0.5
        for i in range(1, fine + 1):
            t = t1 + (t2 - t1) * i / fine
            a1, a2, a3 = p0.lerp(p1, t / t1), p1.lerp(p2, (t - t1) / (t2 - t1)), p2.lerp(p3, (t - t2) / (t3 - t2))
            out.append(a1.lerp(a2, t / t2).lerp(a2.lerp(a3, (t - t1) / (t3 - t1)), (t - t1) / (t2 - t1)))
    return out


def bends(ps, corner):
    """Where the way through the points turns by more than `corner` degrees."""
    return [i + 1 for i, (a, b, c) in enumerate(zip(ps, ps[1:], ps[2:])) if math.degrees((b - a).angle(c - b)) > corner]


def curved(points, corner=48):
    """A line (radius, height) as a soft curve through all points, with edges where it turns sharply."""
    ps = [Vector(p) for i, p in enumerate(points) if i == 0 or (Vector(p) - Vector(points[i - 1])).length > 1e-6]
    out, edges = [ps[0]], [0, *bends(ps, corner), len(ps) - 1]
    for a, b in zip(edges, edges[1:]):
        run = ps[a : b + 1]
        # Beyond the axis the curve goes on as its own mirror picture, so that a dome closes flat.
        first = Vector((-run[1].x, run[1].y)) if run[0].x < 1e-6 else run[0] * 2 - run[1]
        last = Vector((-run[-2].x, run[-2].y)) if run[-1].x < 1e-6 else run[-1] * 2 - run[-2]
        out += through([first, *run, last]) if len(run) > 2 else [run[-1]]
    return [(max(p.x, 0.0), p.y) for p in out]


def flowing(points, corner=60):
    """An outline that flows through a few points, with corners where it turns sharply. For plate() and cushion()."""
    ps = [Vector(p) for p in points]
    edges = [i % len(ps) for i in bends([*ps, ps[0], ps[1]], corner)]
    if not edges:
        return [p[:] for p in through([ps[-1], *ps, ps[0], ps[1]])]
    ps = ps[edges[0] :] + ps[: edges[0]]
    ps.append(ps[0])
    out, edges = [], [0, *bends(ps, corner), len(ps) - 1]
    for a, b in zip(edges, edges[1:]):
        run = ps[a : b + 1]
        out += through([run[0] * 2 - run[1], *run, run[-1] * 2 - run[-2]]) if len(run) > 2 else [run[-1]]
    return [p[:] for p in out]


def turned(profile, m=None, at=(0, 0, 0), n=96, angle=35, soft=True):
    """A body turned about its upright axis from (radius, height) pairs, from the foot up: cups, bottles, bulbs, pins.
    `soft` rounds what lies between the points and keeps the edges."""
    profile = curved(profile) if soft else profile
    vs = [(r * math.cos(2 * math.pi * i / n), r * math.sin(2 * math.pi * i / n), z) for r, z in profile for i in range(n)]
    fs = [(j * n + i, j * n + (i + 1) % n, (j + 1) * n + (i + 1) % n, (j + 1) * n + i) for j in range(len(profile) - 1) for i in range(n)]
    me = bpy.data.meshes.new("turned")
    me.from_pydata(vs, [], fs)
    o = link(bpy.data.objects.new("turned", me))
    o.modifiers.new("weld", "WELD").merge_threshold = 1e-4
    o = dress(solid_copy(o), m, angle)
    o.location = at
    return o


def ball(r, m=None, at=(0, 0, 0)):
    bpy.ops.mesh.primitive_uv_sphere_add(radius=r, segments=64, ring_count=32)
    o = dress(bpy.context.object, m, 80)
    o.location = at
    return o


def ring(r, thick, m=None, at=(0, 0, 0)):
    bpy.ops.mesh.primitive_torus_add(major_radius=r, minor_radius=thick, major_segments=96, minor_segments=24)
    o = dress(bpy.context.object, m, 80)
    o.location = at
    return o


def tube(points, r, m=None, closed=False, smooth=True):
    """A wire, a pipe, a rail or a cable through the points."""
    cu = bpy.data.curves.new("tube", "CURVE")
    cu.dimensions, cu.bevel_depth, cu.bevel_resolution, cu.use_fill_caps, cu.resolution_u = "3D", r, 6, True, 16
    s = cu.splines.new("BEZIER" if smooth else "POLY")
    to = s.bezier_points if smooth else s.points
    to.add(len(points) - 1)
    for p, at in zip(to, points):
        p.co = at if smooth else (*at, 1)
        if smooth:
            p.handle_left_type = p.handle_right_type = "AUTO"
    s.use_cyclic_u = closed
    return dress(solid_copy(link(bpy.data.objects.new("tube", cu))), m, 60)


def coil(r, high, turns, wire, m=None, at=(0, 0, 0)):
    """A spring that stands on `at`."""
    n = int(turns * 36)
    pts = [(r * math.cos(2 * math.pi * turns * i / n), r * math.sin(2 * math.pi * turns * i / n), high * i / n) for i in range(n + 1)]
    o = tube(pts, wire, m, smooth=False)
    o.location = at
    return o


def font(name="plain"):
    here = os.path.join(HERE, FONTS.get(name, name))
    windows = os.path.join("C:/Windows/Fonts", FONTS.get(name, name))
    for p in (here, windows, os.path.join(HERE, FONTS["plain"])):
        if os.path.isfile(p):
            return bpy.data.fonts.load(p, check_existing=True)
    return None


def words(text, size, m=None, at=(0, 0, 0), thick=0.02, face="plain", side="CENTER", space=1.0, wide=None):
    """Letters that lie flat, to be read from above. `size` is their height in cm; `wide` is the most they may take."""
    cu = bpy.data.curves.new("words", "FONT")
    cu.body, cu.size, cu.space_character, cu.resolution_u = text, size * 1.38, space, 8
    f = font(face)
    if f:
        cu.font = f
    cu.align_x, cu.align_y = side.upper(), "CENTER"
    bevel = min(thick * 0.3, size * 0.012)
    cu.extrude, cu.bevel_depth = thick / 2 - bevel, bevel
    o = link(bpy.data.objects.new("words", cu))
    o.location = (0, 0, thick / 2)
    o = dress(solid_copy(o), m, 40)
    if wide and o.dimensions.x > wide:
        o.data.transform(Matrix.Diagonal((wide / o.dimensions.x,) * 2 + (1, 1)))
    o.location = at
    return o


def cut(o, *tools):
    """Takes the shape of `tools` away from `o`. The tools are gone afterwards."""
    bpy.context.view_layer.update()
    for t in tools:
        md = o.modifiers.new("cut", "BOOLEAN")
        md.operation, md.object, md.solver = "DIFFERENCE", t, "EXACT"
    dg = bpy.context.evaluated_depsgraph_get()
    dg.update()
    me = bpy.data.meshes.new_from_object(o.evaluated_get(dg))
    o.modifiers.clear()
    o.data = me
    for t in tools:
        bpy.data.objects.remove(t)
    return dress(o, None)


def stand(o):
    """Turns what lies flat upright, so that it looks at the camera."""
    o.data.transform(Matrix.Rotation(math.radians(90), 4, "X"))
    return o


def group(*things, at=(0, 0, 0)):
    """An empty object that carries the things. `at` is the point they turn about; they keep their places."""
    e = link(bpy.data.objects.new("group", None))
    e.location = at
    for o in things:
        o.parent = e
        o.location = Vector(o.location) - Vector(at)
    return e


def copies(o, places):
    """The same thing at many places. They share their shape, so hundreds cost next to nothing."""
    out = []
    for p in places:
        n = link(bpy.data.objects.new(o.name, o.data))
        n.location, n.rotation_euler, n.scale = p, o.rotation_euler, o.scale
        out.append(n)
    return out


def stitches(points, m, step=0.16, thick=0.016):
    """A seam along the corners of `points`."""
    cu = bpy.data.curves.new("stitches", "CURVE")
    cu.dimensions, cu.bevel_depth = "3D", thick
    for a, b in zip(points, [*points[1:], points[0]]):
        a, b = Vector(a), Vector(b)
        n = max(1, round((b - a).length / step))
        for j in range(n if (b - a).length > step / 8 else 0):
            s = cu.splines.new("POLY")
            s.points.add(1)
            for p, u in zip(s.points, (0.12, 0.80)):
                p.co = (*a.lerp(b, (j + u) / n), 1)
    return dress(link(bpy.data.objects.new("stitches", cu)), m)
