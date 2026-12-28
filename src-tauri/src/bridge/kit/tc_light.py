# Light with a direction. Power 1 is right for the main light of a shot, whatever the size of the scene.
import math
import random

import bpy
from mathutils import Matrix, Vector

from tc_matter import BLACK, lin, plain
from tc_shape import link


def turn_to(o, to, before=None):
    d = Vector(to) - Vector(o.location)
    q = d.to_track_quat("-Z", "Y").to_matrix()
    o.rotation_euler = q.to_euler("XYZ", before) if before else q.to_euler("XYZ")


def air(colour="#9db4cc", power=0.1):
    """The light that comes from everywhere. Keep it low: shadows are what makes a picture deep."""
    s = bpy.context.scene
    s.world = s.world or bpy.data.worlds.new("air")
    s.world.use_nodes = True
    bg = s.world.node_tree.nodes["Background"]
    bg.inputs[0].default_value, bg.inputs[1].default_value = (*lin(colour), 1), power


def soft(at, to=(0, 0, 0), size=9, power=1.0, colour="#fff1dc", high=None, seen=True):
    """A large soft light, like a window with a curtain. Metal mirrors it; `seen=False` stops that."""
    l = bpy.data.lights.new("soft", "AREA")
    l.energy, l.color, l.size = power * 7 * (Vector(at) - Vector(to)).length_squared, lin(colour), size
    if high:
        l.shape, l.size_y = "RECTANGLE", high
    o = link(bpy.data.objects.new("soft", l))
    o.location = at
    turn_to(o, to)
    o.visible_glossy = seen
    return o


def lamp(at, power=1.0, colour="#ffb871", r=0.2, reach=10):
    """A small light in the scene. `reach` is how far away the things are that it should light well."""
    l = bpy.data.lights.new("lamp", "POINT")
    l.energy, l.color, l.shadow_soft_size = power * 5 * reach * reach, lin(colour), r
    o = link(bpy.data.objects.new("lamp", l))
    o.location = at
    o.visible_camera = o.visible_glossy = False
    return o


def pool(at, to=(0, 0, 0), wide=30, power=1.0, colour="#ffe2b8", edge=0.4):
    """A round pool of light on the thing, as from a torch or a desk lamp. `wide` is its angle in degrees."""
    l = bpy.data.lights.new("pool", "SPOT")
    l.energy, l.color = power * 40 * (Vector(at) - Vector(to)).length_squared, lin(colour)
    l.spot_size, l.spot_blend, l.shadow_soft_size = math.radians(wide), edge, 0.6
    o = link(bpy.data.objects.new("pool", l))
    o.location = at
    turn_to(o, to)
    return o


def shade_only(o):
    o.visible_camera = o.visible_glossy = o.visible_diffuse = o.visible_transmission = False


def window(to=(0, 0, 0), way=(0.80, 0.20, -0.62), power=1.0, colour="#ffdcae", bars=True, leaves=True, size=1.0, sky=1.0, sky_colour="#bcd4f2"):
    """Low sun through a window: a patch of light with the shadows of bars and leaves in it, and the cool sky beside it.
    `way` is where the light flies to. `size` 1 lights about 40 cm; 3 for a table, 20 for a hall. At night: power 0.6,
    colour "#86b6da", leaves off. Gives (sun, plant); turn the plant a little to let the shadows move."""
    d = Vector(way).normalized()
    sun = bpy.data.lights.new("sun", "SUN")
    sun.energy, sun.angle, sun.color = 7.5 * power, math.radians(1.1), lin(colour)
    so = link(bpy.data.objects.new("sun", sun))
    so.rotation_euler = d.to_track_quat("-Z", "Y").to_euler()
    black = plain(BLACK, 1.0)
    frame = Matrix.Translation(Vector(to) - d * 70 * size) @ d.to_track_quat("-Z", "Y").to_matrix().to_4x4() @ Matrix.Scale(size, 4)
    panes = [(-41.5, 0, 60, 120), (41.5, 0, 60, 120), (0, 40.5, 143, 60), (0, -38.5, 143, 60)]
    if bars:
        panes += [(-3.1, 0, 1.1, 60), (0, 4.4, 60, 1.1)]
    for x, y, w, h in panes:
        bpy.ops.mesh.primitive_plane_add(size=1)
        p = bpy.context.object
        p.matrix_world = frame @ Matrix.Translation((x, y, 0)) @ Matrix.Diagonal((w, h, 1, 1))
        p.data.materials.append(black)
        shade_only(p)
    plant = link(bpy.data.objects.new("plant", None))
    plant.matrix_world = frame @ Matrix.Translation((9.5, -9.5, 30))
    rnd = random.Random(9)
    for i in range(26 if leaves else 0):
        l, w = rnd.uniform(3.2, 5.6), rnd.uniform(1.0, 1.7)
        half = [j / 14 for j in range(1, 15)]
        vs = [(0, 0, 0)] + [(l * u, w * math.sin(math.pi * u**0.8) * k, 0) for k in (1, -1) for u in half]
        me = bpy.data.meshes.new("leaf")
        me.from_pydata(vs, [], [(0, *range(1, 15), *range(28, 14, -1))])
        me.materials.append(black)
        o = link(bpy.data.objects.new("leaf", me))
        shade_only(o)
        o.parent, u = plant, i / 26
        place = (-13 * u + rnd.uniform(-1, 1), 5.5 * math.sin(u * 2.2) + rnd.uniform(-1, 1), 0)
        o.matrix_basis = Matrix.Translation(place) @ Matrix.Rotation(rnd.uniform(0, 6.28), 4, "Z") @ Matrix.Rotation(rnd.uniform(-0.9, 0.9), 4, "X")
    if sky:
        t, side = Vector(to), -1 if d.x >= 0 else 1
        soft(t + Vector((26 * side, -4, 24)) * size, t, 16 * size, 0.3 * sky * power, sky_colour, 22 * size)
        soft(t + Vector((side, 7, 17)) * size, t, 22 * size, 0.38 * sky * power, "#dfe8f0", 9 * size, seen=False)
    return so, plant


def dust(around=(0, 0, 0), wide=8.0, many=300, size=0.012, colour="#ffe0b0"):
    """Motes in the air. They only show where light falls. Gives a group: let it drift slowly."""
    rnd, vs, fs = random.Random(5), [], []
    for _ in range(many):
        p = Vector([rnd.uniform(-wide, wide) for _ in range(3)])
        r, k = size * rnd.choice((0.8, 1, 1.2, 1.8)), len(vs)
        vs += [p + Vector(a) * r for a in ((1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1))]
        fs += [tuple(k + j for j in f) for f in ((0, 2, 4), (2, 1, 4), (1, 3, 4), (3, 0, 4), (2, 0, 5), (1, 2, 5), (3, 1, 5), (0, 3, 5))]
    me = bpy.data.meshes.new("dust")
    me.from_pydata(vs, [], fs)
    me.materials.append(plain(colour, 1.0))
    o = link(bpy.data.objects.new("dust", me))
    o.location = around
    return o
