# What things are made of. Every function gives a material. `scale` is above 1 for things smaller than a hand.
import math

import bpy

BLACK = "#050505"


def lin(h, k=1.0):
    c = [int(h[i : i + 2], 16) / 255 for i in (1, 3, 5)]
    return [k * (v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4) for v in c]


def shaded(h, k):
    """The same colour, darker below 1 and lighter above it."""
    c = [int(h[i : i + 2], 16) for i in (1, 3, 5)]
    c = [v * k if k <= 1 else 255 - (255 - v) / k for v in c]
    return "#%02x%02x%02x" % tuple(max(0, min(255, round(v))) for v in c)


class Net:
    """A small language for node trees: n.add("ShaderNodeX", {attributes}, Input_Name=value or socket)."""

    def __init__(s, tree):
        s.t = tree

    def add(s, kind, attrs=None, **ins):
        n = s.t.nodes.new(kind)
        for k, v in (attrs or {}).items():
            setattr(n, k, v)
        for k, v in ins.items():
            s.put(n, k, v)
        return n

    def put(s, n, k, v):
        i = n.inputs[int(k[1:])] if k[0] == "_" and k[1:].isdigit() else n.inputs[k.replace("_", " ")]
        if isinstance(v, bpy.types.NodeSocket):
            s.t.links.new(v, i)
        elif isinstance(v, str):
            i.default_value = (*lin(v), 1)
        else:
            i.default_value = v

    def noise(s, vec, scale, detail=6, rough=0.55, dist=0.0):
        return s.add("ShaderNodeTexNoise", Vector=vec, Scale=scale, Detail=detail, Roughness=rough, Distortion=dist).outputs[0]

    def map(s, v, a, b, c=0.0, d=1.0):
        return s.add("ShaderNodeMapRange", _0=v, _1=a, _2=b, _3=c, _4=d).outputs[0]

    def math(s, op, a, b=0.0):
        return s.add("ShaderNodeMath", {"operation": op}, _0=a, _1=b).outputs[0]

    def mix(s, f, a, b):
        n = s.add("ShaderNodeMix", {"data_type": "RGBA"})
        s.put(n, "_0", f)
        s.put(n, "_6", a)
        s.put(n, "_7", b)
        return n.outputs[2]

    def ramp(s, f, stops):
        n = s.add("ShaderNodeValToRGB")
        s.put(n, "_0", f)
        e = n.color_ramp.elements
        while len(e) < len(stops):
            e.new(0.5)
        for i, (p, c) in enumerate(stops):
            e[i].position, e[i].color = p, (*lin(c), 1)
        return n.outputs[0]

    def obj(s, scale=1.0, rot=(0, 0, 0)):
        scale = scale if isinstance(scale, tuple) else (scale,) * 3
        c = s.add("ShaderNodeTexCoord").outputs["Object"]
        return s.add("ShaderNodeMapping", Vector=c, Scale=scale, Rotation=rot).outputs[0]

    def bump(s, h, strength, dist, normal=None):
        n = s.add("ShaderNodeBump", Height=h, Strength=strength, Distance=dist)
        if normal is not None:
            s.put(n, "Normal", normal)
        return n.outputs[0]

    def corners(s, dist, inside=False):
        """1 in the open, less in corners. With `inside` it is less at the outer edges."""
        return s.add("ShaderNodeAmbientOcclusion", {"samples": 6, "inside": inside}, Distance=dist).outputs["AO"]

    def soft_edge(s, r):
        return s.add("ShaderNodeBevel", {"samples": 5}, Radius=r).outputs[0]


def mat(name="own"):
    """An empty material: (material, Net, its Principled node)."""
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    return m, Net(m.node_tree), next(x for x in m.node_tree.nodes if x.type == "BSDF_PRINCIPLED")


def plain(colour, rough=0.5, coat=0.0):
    """One colour and nothing else. For what lies far away or out of focus."""
    m, n, b = mat("plain")
    n.put(b, "Base Color", colour)
    n.put(b, "Roughness", rough)
    n.put(b, "Coat Weight", coat)
    return m


def metal(colour="#d6ab58", worn=0.6, rough=0.2, scratches=0.4, scale=1.0, dirt=None):
    """Brass, steel "#c9c7c1", copper "#b87a4b", black steel "#3a3c40". `worn` 0 is new."""
    m, n, b = mat("metal")
    o = n.obj(scale)
    big, mid, fine = n.noise(o, 0.9, 8, 0.6, 0.4), n.noise(o, 4.0, 8, 0.65), n.noise(o, 34, 4, 0.7)
    grime = n.math("MULTIPLY", n.map(n.corners(0.28 / scale), 0.97, 0.55), n.map(mid, 0.25, 0.6))
    stain = n.math("MULTIPLY", n.map(big, 0.46, 0.72), n.map(mid, 0.35, 0.65))
    dirty = n.math("MINIMUM", n.math("ADD", n.math("MULTIPLY", grime, 1.25 * worn), n.math("MULTIPLY", stain, 0.62 * worn)), 1.0)
    tone = n.mix(n.map(mid, 0.3, 0.7), colour, shaded(colour, 1.35))
    n.put(b, "Base Color", n.mix(dirty, tone, dirt or shaded(colour, 0.32)))
    n.put(b, "Metallic", n.map(dirty, 0.4, 1.0, 1.0, 0.55))
    lines = None
    for i, (a, st) in enumerate([(0.3, 130), (1.25, 110), (2.2, 150), (2.8, 120)]):
        l = n.map(n.noise(n.obj((scale * 2.1, scale * st, scale * 2.1), (0, 0, a)), 1.0, 3, 0.6), 0.672 + i * 0.006, 0.735)
        lines = l if lines is None else n.math("MAXIMUM", lines, l)
    lines = n.math("MULTIPLY", lines, scratches)
    r = n.math("ADD", n.map(n.noise(o, 2.2, 7, 0.62, 0.3), 0.3, 0.7, rough * 0.7, rough * 1.5), n.math("MULTIPLY", dirty, 0.32))
    n.put(b, "Roughness", n.math("ADD", r, n.math("MULTIPLY", lines, 0.10)))
    h = n.math("ADD", n.math("SUBTRACT", n.math("MULTIPLY", fine, 0.10), n.math("MULTIPLY", lines, 0.40)), n.math("MULTIPLY", mid, 0.5 * worn))
    n.put(b, "Normal", n.bump(h, 0.35, 0.010 / scale, n.soft_edge(0.012 / scale)))
    return m


def enamel(colour, chips=0.3, under="#2a2320", scale=1.0):
    """Thick glossy paint: tags, signs, pots, toys, keys of a keyboard. `chips` 0 is new, 1 is very old."""
    m, n, b = mat("enamel")
    o = n.obj(scale)
    chip = 0.80 - 0.19 * chips if chips > 0 else 2.0
    rim = n.map(n.corners(0.10 / scale, True), 0.95, 0.5)
    c = n.map(n.math("ADD", n.noise(o, 5.5, 9, 0.68, 0.5), n.math("MULTIPLY", rim, 0.16)), chip, chip + 0.012)
    dust = n.map(n.noise(o, 3.0, 8, 0.7), 0.42, 0.75, 0, 0.35 * min(1, chips * 2))
    n.put(b, "Base Color", n.mix(c, n.mix(dust, colour, "#6b5a4c"), under))
    n.put(b, "Metallic", n.math("MULTIPLY", c, 0.7))
    n.put(b, "Roughness", n.math("ADD", n.map(n.noise(o, 7, 6, 0.6), 0.3, 0.7, 0.10, 0.26), n.math("MULTIPLY", c, 0.35)))
    n.put(b, "Coat Weight", n.map(c, 0, 1, 1, 0))
    n.put(b, "Coat Roughness", 0.06)
    n.put(b, "Normal", n.bump(n.math("SUBTRACT", n.math("MULTIPLY", n.noise(o, 6.5, 2, 0.4), 0.25), c), 0.5, 0.03 / scale, n.soft_edge(0.035 / scale)))
    return m


def paint(colour, chips=0.35, under="#5b3a28", scale=1.0):
    """Oil paint on sheet steel: lockers, machines, doors. Every object with it gets scratches and a shade of its own."""
    m, n, b = mat("paint")
    chip, info = 0.79 - 0.19 * chips if chips > 0 else 2.0, n.add("ShaderNodeObjectInfo")
    rnd, c = info.outputs["Random"], n.obj(scale)
    v = n.add("ShaderNodeCombineXYZ", _0=n.math("MULTIPLY", rnd, 91.0), _1=n.math("MULTIPLY", rnd, 37.0), _2=0.0).outputs[0]
    o = n.add("ShaderNodeVectorMath", {"operation": "ADD"}, _0=c, _1=v).outputs[0]
    rim = n.map(n.corners(0.22 / scale, True), 0.97, 0.55)
    k = n.map(n.math("ADD", n.noise(o, 1.9, 10, 0.72, 0.6), n.math("MULTIPLY", rim, 0.17)), chip, chip + 0.012)
    dust = n.map(n.noise(o, 0.5, 8, 0.7), 0.40, 0.75, 0, 0.5 * min(1, chips * 2))
    hue = n.add("ShaderNodeHueSaturation", Hue=0.5, Saturation=n.map(rnd, 0, 1, 0.85, 1.08), Value=n.map(rnd, 0, 1, 0.86, 1.14), Color=colour).outputs[0]
    n.put(b, "Base Color", n.mix(k, n.mix(dust, hue, "#5d6458"), n.mix(n.map(n.noise(o, 6, 5, 0.6), 0.4, 0.6), under, "#6a3a20")))
    n.put(b, "Metallic", n.math("MULTIPLY", k, 0.5))
    n.put(b, "Roughness", n.math("ADD", n.map(n.noise(o, 1.3, 8, 0.66), 0.3, 0.7, 0.22, 0.46), n.math("MULTIPLY", k, 0.25)))
    n.put(b, "Coat Weight", 0.4)
    n.put(b, "Coat Roughness", 0.18)
    n.put(b, "Normal", n.bump(n.math("SUBTRACT", n.math("MULTIPLY", n.noise(o, 5, 4, 0.6), 0.3), k), 0.45, 0.03 / scale, n.soft_edge(0.05 / scale)))
    return m


def wood(dark="#2a100a", light="#6b3018", gloss=0.38, along=0.0, scale=1.0):
    """The grain runs along x; `along` turns it, in degrees. Oak: "#7a5230", "#b98a55". Birch: "#c9a878", "#e6cfa6"."""
    m, n, b = mat("wood")
    r = (0, 0, math.radians(along))
    big = n.noise(n.obj((0.045 * scale, 0.30 * scale, 0.3 * scale), r), 1.0, 3, 0.5, 1.4)
    ring = n.math("PINGPONG", n.math("MULTIPLY", big, 9.0), 1.0)
    fibre = n.noise(n.obj((0.22 * scale, 9.0 * scale, 9.0 * scale), r), 1.0, 8, 0.7, 0.2)
    pore = n.map(n.noise(n.obj((1.1 * scale, 42 * scale, 42 * scale), r), 1.0, 3, 0.6), 0.60, 0.68)
    tone = n.ramp(n.math("ADD", n.math("MULTIPLY", ring, 0.42), n.math("MULTIPLY", fibre, 0.62)), [(0.15, dark), (0.52, light), (0.85, dark)])
    n.put(b, "Base Color", n.mix(n.math("MULTIPLY", pore, 0.8), tone, shaded(dark, 0.3)))
    n.put(b, "Roughness", n.math("ADD", n.map(n.noise(n.obj(0.5 * scale), 1.0, 8, 0.65), 0.3, 0.7, gloss * 0.6, gloss * 1.5), n.math("MULTIPLY", pore, 0.3)))
    n.put(b, "Coat Weight", 0.35)
    n.put(b, "Coat Roughness", 0.22)
    n.put(b, "Normal", n.bump(n.math("SUBTRACT", n.math("MULTIPLY", fibre, 0.5), pore), 0.55, 0.012 / scale))
    return m


def leather(colour="#9c5a2a", worn=0.35, scale=1.0):
    m, n, b = mat("leather")
    o, rubbed = n.obj(scale), shaded(colour, 1.45)
    v = n.add("ShaderNodeTexVoronoi", {"feature": "DISTANCE_TO_EDGE"}, Vector=o, Scale=9.0).outputs[0]
    big = n.noise(o, 0.8, 9, 0.68, 0.4)
    rub = n.math("MULTIPLY", n.map(n.corners(max(0.02, worn) / scale, True), 0.97, 0.6), n.map(n.noise(o, 3, 8, 0.7), 0.3, 0.6))
    scuff = n.map(n.noise(n.obj((scale * 0.8, scale, scale * 9), (0, 0.5, 0)), 1.6, 8, 0.75), 0.60, 0.72)
    tone = n.mix(n.map(big, 0.3, 0.7), shaded(colour, 0.55), colour)
    tone = n.mix(n.math("MULTIPLY", scuff, min(1.0, worn * 1.4)), tone, rubbed)
    n.put(b, "Base Color", n.mix(rub, tone, rubbed))
    n.put(b, "Roughness", n.map(n.noise(o, 2.2, 8, 0.7), 0.3, 0.7, 0.30, 0.58))
    n.put(b, "Coat Weight", 0.25)
    n.put(b, "Coat Roughness", 0.3)
    n.put(b, "Normal", n.bump(n.math("ADD", n.math("MULTIPLY", n.map(v, 0, 0.12), 0.5), n.math("MULTIPLY", big, 1.2)), 0.4, 0.03 / scale))
    return m


def paper(colour="#efe5cd", stains=0.3, scale=1.0):
    """Paper and card, with fibres. `stains` 0 is fresh from the press."""
    m, n, b = mat("paper")
    o = n.obj(scale)
    spots = n.math("MULTIPLY", n.map(n.noise(o, 0.35, 9, 0.7), 0.45, 0.75), stains)
    n.put(b, "Base Color", n.mix(spots, colour, shaded(colour, 0.6)))
    n.put(b, "Roughness", 0.8)
    n.put(b, "Sheen Weight", 0.2)
    fibre = n.noise(n.obj((scale, 14 * scale, scale), (0, 0, 0.4)), 6, 4, 0.7)
    n.put(b, "Normal", n.bump(n.math("ADD", n.noise(o, 26, 5, 0.7), n.math("MULTIPLY", fibre, 0.5)), 0.35, 0.02 / scale))
    return m


def printed(file, rough=0.6, shine=0.0, clear=False):
    """A picture as a material, for sheet() and picture(). `file` is a path in the folder IN. `shine` is for screens."""
    m, n, b = mat("printed")
    uv = n.add("ShaderNodeTexCoord").outputs["UV"]
    t = n.add("ShaderNodeTexImage", {"image": bpy.data.images.load(file, check_existing=True), "extension": "EXTEND"}, Vector=uv)
    n.put(b, "Base Color", t.outputs[0])
    n.put(b, "Roughness", rough)
    n.put(b, "Normal", n.bump(n.noise(n.obj(), 30, 5, 0.7), 0.12, 0.01))
    if shine:
        n.put(b, "Emission Color", t.outputs[0])
        n.put(b, "Emission Strength", shine)
    if clear:
        n.put(b, "Alpha", t.outputs[1])
    return m


def cloth(colour="#3c4f63", scale=1.0):
    m, n, b = mat("cloth")
    o = n.obj(scale)
    warp = n.add("ShaderNodeTexWave", {"bands_direction": "X"}, Vector=o, Scale=5.0, Distortion=0.6).outputs[1]
    weft = n.add("ShaderNodeTexWave", {"bands_direction": "Y"}, Vector=o, Scale=5.0, Distortion=0.6).outputs[1]
    weave = n.math("MAXIMUM", warp, weft)
    n.put(b, "Base Color", n.mix(n.math("ADD", n.math("MULTIPLY", weave, 0.6), n.map(n.noise(o, 0.6, 8, 0.7), 0.3, 0.8, 0, 0.4)), shaded(colour, 0.6), colour))
    n.put(b, "Roughness", 0.9)
    n.put(b, "Sheen Weight", 0.5)
    n.put(b, "Normal", n.bump(weave, 0.5, 0.03 / scale))
    return m


def plastic(colour="#e8e6e1", rough=0.32):
    """Clean moulded plastic: cases of devices, toys, buttons."""
    m, n, b = mat("plastic")
    o = n.obj()
    n.put(b, "Base Color", colour)
    n.put(b, "Roughness", n.map(n.noise(o, 1.5, 8, 0.65), 0.3, 0.7, rough * 0.8, rough * 1.25))
    n.put(b, "Subsurface Weight", 0.05)
    n.put(b, "Normal", n.bump(n.noise(o, 60, 3, 0.6), 0.06, 0.01, n.soft_edge(0.03)))
    return m


def clear(colour="#e9f6f2", bend=1.14, rough=0.03):
    """Glass. `bend` 1.45 is thick real glass; near 1.1 one still sees what lies inside. It lets light through."""
    m, n, b = mat("clear")
    out = next(x for x in m.node_tree.nodes if x.type == "OUTPUT_MATERIAL")
    n.put(b, "Base Color", colour)
    n.put(b, "Roughness", rough)
    n.put(b, "Transmission Weight", 1.0)
    n.put(b, "IOR", bend)
    n.put(b, "Coat Weight", 0.4)
    n.put(b, "Coat Roughness", 0.1)
    mx = n.add("ShaderNodeMixShader")
    n.put(mx, "_0", n.add("ShaderNodeLightPath").outputs["Is Shadow Ray"])
    n.put(mx, "_1", b.outputs[0])
    n.put(mx, "_2", n.add("ShaderNodeBsdfTransparent", Color=shaded(colour, 0.9)).outputs[0])
    n.put(out, "Surface", mx.outputs[0])
    return m


def stone(ground="#3f4a48", chips=("#a99f8a", "#4f5c58", "#7c4a38", "#c9bfa6"), scale=1.0):
    """A polished floor with chips of stone in it."""
    m, n, b = mat("stone")
    o = n.obj(scale)
    v = n.add("ShaderNodeTexVoronoi", Vector=o, Scale=0.9)
    f = n.add("ShaderNodeSeparateColor", _0=v.outputs["Color"]).outputs[0]
    k = max(1, len(chips) - 1)
    tones = n.ramp(f, [(i / k, c) for i, c in enumerate(chips)])
    n.put(b, "Base Color", n.mix(n.map(v.outputs["Distance"], 0.28, 0.36), tones, ground))
    n.put(b, "Roughness", n.map(n.noise(o, 0.08, 8, 0.7), 0.3, 0.7, 0.10, 0.30))
    return m


def wall(colour="#2c5054", scale=1.0):
    m, n, b = mat("wall")
    o = n.obj(scale)
    n.put(b, "Base Color", n.mix(n.map(n.noise(o, 0.05, 9, 0.7), 0.3, 0.7), shaded(colour, 0.8), shaded(colour, 1.12)))
    n.put(b, "Roughness", 0.75)
    n.put(b, "Normal", n.bump(n.noise(o, 0.8, 8, 0.7), 0.3, 0.2 / scale))
    return m


def glow(colour="#ffc98a", off="#cfc8ba", power=6.0):
    """Shines by itself. move(thing, keys, "glow") goes from 0, dark, to 1."""
    m, n, b = mat("glow")
    c = n.add("ShaderNodeObjectInfo").outputs["Color"]
    f = n.add("ShaderNodeSeparateColor", _0=c).outputs[0]
    rim = n.add("ShaderNodeLayerWeight", Blend=0.35).outputs["Facing"]
    n.put(b, "Base Color", off)
    n.put(b, "Roughness", 0.22)
    n.put(b, "Coat Weight", 0.6)
    n.put(b, "Emission Color", colour)
    n.put(b, "Emission Strength", n.math("MULTIPLY", f, n.map(rim, 0, 1, power * 1.4, power * 0.5)))
    return m
