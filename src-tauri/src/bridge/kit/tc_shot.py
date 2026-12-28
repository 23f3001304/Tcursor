# The stage, the camera, everything that moves, and the render that keeps to its time.
import json
import math
import os
import time

import bpy
from mathutils import Vector

from tc_light import air, turn_to
from tc_shape import HERE

SIZES = {"wide": (1920, 1080), "tall": (1080, 1920), "square": (1440, 1440), "classic": (1440, 1080)}
SHOT = {"secs": 4.0, "moves": [], "each": [], "camera": None, "began": time.time()}
# How long pictures may take together, in seconds. TCursor ends everything after 15 minutes.
MOST = 11.5 * 60
FEWEST = 24
# TCursor puts the pictures together at this pace.
FPS = 30


def told():
    """What TCursor said about this computer: the room on its graphics card in MiB, or nothing when nobody knows."""
    try:
        with open(os.path.join(HERE, "told.json"), encoding="utf-8") as f:
            return json.load(f)
    except (OSError, ValueError):
        return {}


def shot(secs=4.0, size="wide", colours="film", clear=False):
    """Begin every script with it: an empty stage. `colours` "true" keeps the exact colours of a brand. `clear` leaves
    the ground see-through."""
    bpy.ops.wm.read_factory_settings(use_empty=True)
    s = bpy.context.scene
    SHOT.update(secs=float(secs), moves=[], each=[], camera=None)
    s.render.engine = "CYCLES"
    s.render.resolution_x, s.render.resolution_y = SIZES.get(size, size if isinstance(size, tuple) else SIZES["wide"])
    c = s.cycles
    c.use_adaptive_sampling, c.adaptive_threshold, c.samples = True, 0.02, 96
    c.max_bounces, c.diffuse_bounces, c.glossy_bounces, c.transmission_bounces = 10, 4, 5, 10
    c.sample_clamp_indirect = 6.0
    s.render.use_persistent_data = True
    s.render.film_transparent = clear
    s.view_settings.view_transform = "AgX" if colours == "film" else "Standard"
    if colours == "film":
        s.view_settings.look = "AgX - Medium High Contrast"
    s.render.image_settings.file_format = "PNG"
    s.render.image_settings.color_mode = "RGBA" if clear else "RGB"
    air()
    return s


# How a value goes from one key to the next.
def even(u):
    return u * u * u * (u * (6 * u - 15) + 10)


def spring(u, f=15.0, d=6.5):
    return 0.0 if u <= 0 else 1 - math.exp(-d * u) * math.cos(f * u)


EASES = {
    "line": lambda u: u,
    "even": even,
    "in": lambda u: u**2.4,
    "out": lambda u: 1 - (1 - u) ** 2.8,
    "back": lambda u: 1 + 2.3 * (u - 1) ** 3 + 1.3 * (u - 1) ** 2,
    "hold": lambda u: 0.0 if u < 1 else 1.0,
}


def as_list(v):
    return [float(x) for x in v] if hasattr(v, "__len__") else [float(v)]


def value(keys, t):
    """The value of [(second, value, ease), ...] at `t`. A key's ease is the way to it; "spring" swings past it."""
    keys = [(float(k[0]), as_list(k[1]), k[2] if len(k) > 2 else "even") for k in keys]
    now = keys[0][1]
    for (a, v0, _), (b, v1, how) in zip(keys, keys[1:]):
        if t <= a:
            break
        if how == "spring":
            f = spring(t - a)
        else:
            f = EASES.get(how, even)(min(1.0, (t - a) / max(1e-6, b - a)))
        now = [x + (y - x) * f for x, y in zip(v0, v1)]
        if t < b:
            break
    return now


def move(thing, keys, what="at"):
    """Keys as [(second, value, ease), ...]. `what`: "at" (x, y, z), "turn" in degrees (x, y, z), "size" one number or
    three, "glow" from 0 to 1 for things made of glow(), "power" of a light as a share of its own."""
    SHOT["moves"].append((thing, keys, what))
    if what == "power":
        thing["full"] = thing.data.energy
    return thing


def each(f):
    """f(t) runs for every picture, after all moves. For what no keys can say, such as a pin that rides on a tooth."""
    SHOT["each"].append(f)
    return f


def glide(ks, t):
    """A smooth way through [(second, point), ...] that never stops in between."""
    n = len(ks)
    if t <= ks[0][0]:
        return ks[0][1].copy()
    if t >= ks[-1][0]:
        return ks[-1][1].copy()
    i = next(j for j in range(n - 1) if ks[j][0] <= t <= ks[j + 1][0])
    (t0, p0), (t1, p1) = ks[i], ks[i + 1]
    h = t1 - t0
    x = (t - t0) / h

    def slope(j):
        if j in (0, n - 1):
            return p0 * 0
        return (ks[j + 1][1] - ks[j - 1][1]) / (ks[j + 1][0] - ks[j - 1][0])

    a, b = slope(i) * h, slope(i + 1) * h
    return p0 * (2 * x**3 - 3 * x * x + 1) + a * (x**3 - 2 * x * x + x) + p1 * (3 * x * x - 2 * x**3) + b * (x**3 - x * x)


def camera(way, lens=60, blur=0.5):
    """`way`: [(second, from, to), ...] or [(second, from, to, sharp), ...], where `sharp` is the point in focus, else
    `to`. One entry stands still. `lens` 35 is wide, 85 is close. `blur` 0 is all sharp, 1 is as near as a macro."""
    data = bpy.data.cameras.new("camera")
    data.lens, data.clip_start, data.clip_end = lens, 0.02, 20000
    o = bpy.data.objects.new("camera", data)
    bpy.context.scene.collection.objects.link(o)
    bpy.context.scene.camera = o
    eye = [(float(k[0]), Vector(k[1])) for k in way]
    goal = [(float(k[0]), Vector(k[2])) for k in way]
    sharp = [(float(k[0]), Vector(k[3] if len(k) > 3 else k[2])) for k in way]
    first = max(0.1, (sharp[0][1] - eye[0][1]).length)
    data.dof.use_dof = blur > 0
    data.dof.aperture_fstop = lens / 1000 / max(1e-6, blur * 0.09 * first)

    def aim(t):
        o.location = glide(eye, t)
        turn_to(o, glide(goal, t), o.rotation_euler.copy())
        look = o.rotation_euler.to_matrix() @ Vector((0, 0, -1))
        data.dof.focus_distance = max(0.05, (glide(sharp, t) - o.location).dot(look))

    SHOT["camera"] = aim
    aim(0.0)
    return o


def pose(t):
    for thing, keys, what in SHOT["moves"]:
        v = value(keys, t)
        if what == "at":
            thing.location = v
        elif what == "turn":
            thing.rotation_euler = [math.radians(x) for x in v]
        elif what == "size":
            thing.scale = v * 3 if len(v) == 1 else v
        elif what == "glow":
            thing.color = (v[0], 0, 0, 1)
        elif what == "power":
            thing.data.energy = thing["full"] * v[0]
        else:
            raise ValueError(f'move() does not know "{what}". It is at, turn, size, glow or power.')
    for f in SHOT["each"]:
        f(t)
    if SHOT["camera"]:
        SHOT["camera"](t)


def tracks():
    out = []
    for o in bpy.context.scene.objects:
        out += [(o, p) for p in ("location", "rotation_euler", "scale", "color")]
        if o.type == "LIGHT":
            out.append((o.data, "energy"))
        if o.type == "CAMERA":
            out += [(o.data, "lens"), (o.data.dof, "focus_distance"), (o.data.dof, "aperture_fstop")]
    return out


def bake(fps, count):
    """Writes down where everything is in every picture, so that what moves is smeared as in a real camera."""
    all_, seen = tracks(), []
    read = lambda o, p: tuple(getattr(o, p)) if hasattr(getattr(o, p), "__len__") else getattr(o, p)
    for n in range(-1, count + 1):
        pose(n / fps)
        seen.append([read(o, p) for o, p in all_])
    bpy.context.preferences.edit.keyframe_new_interpolation_type = "LINEAR"
    for i, (o, p) in enumerate(all_):
        if any(row[i] != seen[0][i] for row in seen):
            for n, row in enumerate(seen):
                setattr(o, p, row[i])
                o.keyframe_insert(p, frame=n - 1)


def device():
    """The graphics card when it has room, else the processor."""
    c, room = bpy.context.scene.cycles, told().get("room")
    c.device, c.use_denoising, c.denoiser = "CPU", True, "OPENIMAGEDENOISE"
    if room is not None and room < 2500:
        return "the processor, since the graphics card is full"
    p = bpy.context.preferences.addons["cycles"].preferences
    for kind in ("OPTIX", "CUDA", "HIP", "ONEAPI", "METAL"):
        try:
            p.compute_device_type = kind
        except TypeError:
            continue
        p.get_devices()
        if any(d.type == kind for d in p.devices):
            for d in p.devices:
                d.use = d.type == kind
            c.device = "GPU"
            if kind == "OPTIX":
                c.denoiser = "OPTIX"
            return "the graphics card"
    return "the processor"


def draw(path, frame=None):
    s = bpy.context.scene
    if frame is not None:
        s.frame_set(frame)
    s.render.filepath = path
    t = time.time()
    bpy.ops.render.render(write_still=True)
    return time.time() - t


def say(done, of):
    with open(os.path.join(HERE, "now.txt"), "w", encoding="utf-8") as f:
        f.write(f"{done} {of}")


def still(t=None, name="shot"):
    """One picture of the moment `t`, else of the last one."""
    where = device()
    pose(SHOT["secs"] if t is None else t)
    say(0, 1)
    took = draw(os.path.join(HERE, "out", name + ".png"))
    s = bpy.context.scene.render
    return f"{name}: {s.resolution_x} x {s.resolution_y}, {took:.0f} s on {where}"


def fits(left, count):
    """Finds size and care so that all pictures are done in time: it draws one from the middle and counts."""
    s = bpy.context.scene
    full = (s.render.resolution_x, s.render.resolution_y)
    spare = os.path.join(HERE, "try.png")
    draw(spare, 0)
    for share, samples in ((1, 96), (1, 48), (2 / 3, 64), (2 / 3, 40), (1 / 2, 48), (1 / 2, FEWEST), (1 / 3, FEWEST)):
        s.render.resolution_x, s.render.resolution_y = (round(v * share / 2) * 2 for v in full)
        s.cycles.samples = samples
        each_ = draw(spare, count // 2)
        if each_ * count < left - (time.time() - SHOT["began"]):
            return each_
    raise RuntimeError(f"This scene takes {each_:.0f} s a picture, which is too long for {count} of them. Make it shorter, or give it fewer things and less glass.")


def film(name="shot", blur=0.7):
    """All pictures of the shot. It draws as large and as clean as the time allows and says what it chose."""
    s = bpy.context.scene
    count = max(2, round(SHOT["secs"] * FPS))
    if SHOT["secs"] > 12:
        raise ValueError("A rendered shot is at most 12 seconds long. Make several, and cut between them.")
    where = device()
    s.render.fps = FPS
    bake(FPS, count)
    s.render.use_motion_blur, s.render.motion_blur_shutter = blur > 0, blur
    each_ = fits(MOST, count)
    to = os.path.join(HERE, "out", name)
    os.makedirs(to, exist_ok=True)
    for n in range(count):
        if time.time() - SHOT["began"] > MOST + 100:
            raise RuntimeError(f"Only {n} of {count} pictures were done in time. Make the shot shorter.")
        say(n, count)
        draw(os.path.join(to, f"{n:04d}.png"), n)
    r = s.render
    return f"{name}: {count} pictures, {r.resolution_x} x {r.resolution_y}, {s.cycles.samples} rays, {each_:.1f} s each on {where}"
