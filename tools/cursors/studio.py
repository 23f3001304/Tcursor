"""Runs inside Blender: lights the solids in a studio and photographs them from straight above.

blender --background --factory-startup --python studio.py -- jobs.json"""
import json
import math
import sys
import traceback

import bpy
import numpy as np

job = json.load(open(sys.argv[sys.argv.index("--") + 1]))


def lin(h, k=1.0):
    c = [int(h[i:i + 2], 16) / 255 for i in (1, 3, 5)]
    return [k * (v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4) for v in c]


def room(kind):
    """The light around the cursor: x to the right, y up the picture, z to the camera."""
    h, w = 256, 512
    u, v = np.meshgrid((np.arange(w) + 0.5) / w, (np.arange(h) + 0.5) / h)
    a, e = -(u - 0.5) * 2 * np.pi, (v - 0.5) * np.pi
    d = np.stack([np.cos(e) * np.cos(a), np.cos(e) * np.sin(a), np.sin(e)], -1)

    def box(at, wide, soft, light):
        n = np.array(at, float) / np.linalg.norm(at)
        x = np.cross([0, 0, 1.0], n)
        x /= np.linalg.norm(x)
        y = np.cross(n, x)
        f = np.maximum(d @ n, 1e-4)
        px, py = np.abs(d @ x) / f, np.abs(d @ y) / f
        s = lambda q, m: 1 / (1 + np.exp(np.clip((q - m) / soft, -40, 40)))
        return (np.where(d @ n > 0, s(px, wide[0]) * s(py, wide[1]), 0))[..., None] * np.array(light)

    y = d[..., 1:2]
    if kind == "metal":
        q = y + 0.18 * d[..., :1] + 0.05
        up = 1.15 - 0.95 * np.clip(q, 0, 1) ** 0.55
        low = 0.02 + 0.85 * np.clip(-q, 0, 1) ** 1.5
        k = 1 / (1 + np.exp(np.clip(-q / 0.018, -40, 40)))
        out = up * k * np.array([0.88, 0.96, 1.10]) + low * (1 - k) * np.array([1.05, 1.0, 0.95])
        out = out + box((-0.6, 0.7, 0.5), (0.40, 0.22), 0.02, (7, 7, 7)) + box((0.95, 0.10, 0.25), (0.08, 0.8), 0.02, (3, 3, 3.2))
    elif kind == "day":
        out = (0.13 + 0.12 * y) * np.array([1.0, 0.99, 1.03])
        out = out + box((-0.6, 0.8, 0.7), (0.5, 0.4), 0.10, (13, 12.6, 12))
    else:
        out = (0.26 + 0.22 * y) * np.array([0.94, 1.0, 1.10])
        out = out + box((-0.6, 0.85, 0.55), (0.42, 0.26), 0.03, (17, 16.5, 16)) + box((0.95, -0.3, 0.35), (0.12, 0.8), 0.04, (2.2, 2.6, 2.7))
    im = bpy.data.images.new("room", w, h, float_buffer=True)
    im.pixels.foreach_set(np.concatenate([out, np.ones((h, w, 1))], -1).astype(np.float32).ravel())
    im.pack()
    return im


def scene():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    s = bpy.context.scene
    s.render.engine = "CYCLES"
    p = bpy.context.preferences.addons["cycles"].preferences
    p.compute_device_type = "OPTIX"
    p.get_devices()
    for d in p.devices:
        d.use = d.type == "OPTIX"
    c = s.cycles
    c.device, c.samples, c.use_adaptive_sampling = "GPU", job.get("samples", 128), False
    c.use_denoising, c.max_bounces, c.transmission_bounces = True, 12, 12
    c.caustics_reflective = c.caustics_refractive = True
    s.render.use_persistent_data = True
    s.render.film_transparent = True
    s.render.image_settings.file_format, s.render.image_settings.color_mode = "PNG", "RGBA"
    s.render.image_settings.color_depth = "16"
    cam = bpy.data.objects.new("cam", bpy.data.cameras.new("cam"))
    cam.data.type, cam.data.ortho_scale, cam.location = "ORTHO", 128, (0, 0, 200)
    cam.data.clip_end = 1000
    s.collection.objects.link(cam)
    s.camera = cam
    s.world = bpy.data.worlds.new("w")
    s.world.use_nodes = True
    return s


def light(s, kind, power):
    n = s.world.node_tree
    n.nodes.clear()
    env, bg, out = [n.nodes.new(k) for k in ("ShaderNodeTexEnvironment", "ShaderNodeBackground", "ShaderNodeOutputWorld")]
    env.image = room(kind)
    bg.inputs[1].default_value = power
    n.links.new(env.outputs[0], bg.inputs[0])
    n.links.new(bg.outputs[0], out.inputs[0])


def material(m):
    mat = bpy.data.materials.new("m")
    mat.use_nodes = True
    n, l = mat.node_tree.nodes, mat.node_tree.links
    b = next(x for x in n if x.type == "BSDF_PRINCIPLED")
    for k, v in m.items():
        if k in b.inputs:
            b.inputs[k].default_value = (*lin(v), 1) if isinstance(v, str) else v
    if "glow" in m:
        b.inputs["Emission Strength"].default_value = m["glow"]
    if "ramp" in m:
        tc, sep, r = n.new("ShaderNodeTexCoord"), n.new("ShaderNodeSeparateXYZ"), n.new("ShaderNodeValToRGB")
        mp = n.new("ShaderNodeMapRange")
        mp.inputs[1].default_value, mp.inputs[2].default_value = m.get("span", (50, -50))
        l.new(tc.outputs["Object"], sep.inputs[0])
        l.new(sep.outputs["Y"], mp.inputs[0])
        l.new(mp.outputs[0], r.inputs[0])
        e = r.color_ramp.elements
        while len(e) < len(m["ramp"]):
            e.new(0.5)
        for i, c in enumerate(m["ramp"]):
            e[i].position, e[i].color = i / (len(m["ramp"]) - 1), (*lin(c), 1)
        l.new(r.outputs[0], b.inputs["Base Color"])
    if "rim" in m:
        colour, sharp = m["rim"]
        lw, pw, mix = n.new("ShaderNodeLayerWeight"), n.new("ShaderNodeMath"), n.new("ShaderNodeMix")
        pw.operation, mix.data_type = "POWER", "RGBA"
        pw.inputs[1].default_value = sharp
        l.new(lw.outputs["Facing"], pw.inputs[0])
        l.new(pw.outputs[0], mix.inputs[0])
        for k in m.get("rims", ["Base Color"]):
            was = b.inputs[k].links[0].from_socket if b.inputs[k].is_linked else None
            if was:
                l.new(was, mix.inputs[6])
            else:
                mix.inputs[6].default_value = b.inputs[k].default_value
            mix.inputs[7].default_value = (*lin(colour), 1)
            l.new(mix.outputs[2], b.inputs[k])
    if "bands" in m:
        size, deep, tone, way = m["bands"]
        tc, tex, bump = n.new("ShaderNodeTexCoord"), n.new("ShaderNodeTexWave"), n.new("ShaderNodeBump")
        tex.inputs["Scale"].default_value, tex.inputs["Distortion"].default_value = size, 1.6
        tex.inputs["Detail"].default_value, tex.inputs["Detail Scale"].default_value = 0.0, 0.45
        bump.inputs["Strength"].default_value, bump.inputs["Distance"].default_value = deep, 2.0
        mix = n.new("ShaderNodeMix")
        mix.data_type = "RGBA"
        mix.inputs[6].default_value, mix.inputs[7].default_value = (*lin(tone), 1), b.inputs["Base Color"].default_value
        turned = n.new("ShaderNodeMapping")
        turned.inputs["Rotation"].default_value = (0, 0, math.radians(way + 90))
        l.new(tc.outputs["Object"], turned.inputs["Vector"])
        l.new(turned.outputs[0], tex.inputs["Vector"])
        l.new(tex.outputs[1], bump.inputs["Height"])
        l.new(tex.outputs[1], mix.inputs[0])
        l.new(mix.outputs[2], b.inputs["Base Color"])
        l.new(bump.outputs[0], b.inputs["Normal"])
    if "grain" in m:
        size, deep = m["grain"]
        tc, tex, bump = n.new("ShaderNodeTexCoord"), n.new("ShaderNodeTexNoise"), n.new("ShaderNodeBump")
        tex.inputs["Scale"].default_value, tex.inputs["Detail"].default_value = size, 6
        bump.inputs["Strength"].default_value, bump.inputs["Distance"].default_value = deep, 1.0
        l.new(tc.outputs["Object"], tex.inputs["Vector"])
        l.new(tex.outputs[0], bump.inputs["Height"])
        l.new(bump.outputs[0], b.inputs["Normal"])
    return mat


def body(s, path, mat, z):
    f = np.load(path)
    me = bpy.data.meshes.new("b")
    p, t = f["p"], f["t"]
    me.vertices.add(len(p))
    me.vertices.foreach_set("co", p.ravel())
    me.loops.add(t.size)
    me.loops.foreach_set("vertex_index", t.ravel())
    me.polygons.add(len(t))
    me.polygons.foreach_set("loop_start", np.arange(0, t.size, 3, dtype=np.int32))
    me.update(calc_edges=True)
    me.polygons.foreach_set("use_smooth", np.ones(len(t), dtype=bool))
    me.normals_split_custom_set_from_vertices(f["n"].tolist())
    me.materials.append(mat)
    o = bpy.data.objects.new("b", me)
    o.location[2] = z
    s.collection.objects.link(o)
    return o


def turn(o, deg):
    """Turns a body around the middle of the sheet, clockwise as it is seen."""
    a, y = math.radians(-deg), 2.0
    o.rotation_euler[2] = a
    o.location[0], o.location[1] = math.sin(a) * y, y - math.cos(a) * y


def main():
    s = scene()
    for look in job["looks"]:
        light(s, look.get("room", "soft"), look.get("power", 1.0))
        s.view_settings.view_transform = "Standard"
        for shot in look["shots"]:
            all_ = [(body(s, p["mesh"], material(p["mat"]), p.get("z", 0)), p) for p in shot["parts"]]
            s.render.resolution_x = s.render.resolution_y = shot["size"]
            for deg, out in shot["out"]:
                for o, p in all_:
                    if not p.get("still"):
                        turn(o, deg)
                s.render.filepath = out
                bpy.ops.render.render(write_still=True)
            for o, _ in all_:
                me = o.data
                bpy.data.objects.remove(o)
                bpy.data.meshes.remove(me)


try:
    main()
    said = "ok"
except Exception:
    said = traceback.format_exc()
open(job["done"], "w").write(said)
