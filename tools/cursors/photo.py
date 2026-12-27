"""Photographed packs: writes the solids, has Blender light them and finishes the pictures."""
import json
import os
import subprocess
import time
from concurrent.futures import ProcessPoolExecutor as Pool

import cv2
import numpy as np
from PIL import Image
from scipy.ndimage import gaussian_filter

import flat
import shapes as S
import solid
from packs import PHOTO

FRAMES = 30
SMALL = 192


def _parts(job):
    name, kind, folder = job
    out = []
    for i, p in enumerate(PHOTO[name]["parts"](kind)):
        path = f"{folder}/{name}-{kind}-{i}.npz"
        solid.one((path, p["mask"], p["body"], p["grow"], p["crease"]))
        out.append(dict(mesh=path, mat=p["mat"], z=p["z"], still=p["still"]))
    return name, kind, out


def blender(looks, folder, samples, most=900):
    done = f"{folder}/done.txt"
    if os.path.exists(done):
        os.remove(done)
    with open(f"{folder}/jobs.json", "w") as f:
        json.dump(dict(looks=looks, done=done, samples=samples), f)
    here = os.path.dirname(os.path.abspath(__file__)).replace("\\", "/")
    subprocess.run(["blender-launcher.exe", "--background", "--factory-startup", "--python", f"{here}/studio.py", "--", f"{folder}/jobs.json"])
    start = time.time()
    while not os.path.exists(done) and time.time() - start < most:
        time.sleep(0.25)
    time.sleep(0.2)
    said = open(done).read() if os.path.exists(done) else "Blender gave no answer"
    if said != "ok":
        raise RuntimeError(said)


def shoot(names, kinds, folder, size, samples=128, frames=False):
    """Pictures at `size`, or with `frames` the whole turn of the waiting state."""
    with Pool(S.WORKERS) as pool:
        made = list(pool.map(_parts, [(n, k, folder) for n in names for k in kinds]))
    looks = []
    for n in names:
        shots = []
        for name, kind, parts in made:
            if name == n:
                turns = [(360 * i / FRAMES, f"{folder}/{n}-{kind}-{i:02}.png") for i in range(FRAMES)] if frames else [(0, f"{folder}/{n}-{kind}.png")]
                shots.append(dict(parts=parts, size=size, out=turns))
        looks.append(dict(room=PHOTO[n].get("room", "soft"), power=PHOTO[n].get("power", 1.0), shots=shots))
    blender(looks, folder, samples)


def finish(name, path, size):
    """Shadow, glow and see-through glass, and the size it is kept at."""
    look = PHOTO[name]
    px = cv2.imread(path, cv2.IMREAD_UNCHANGED).astype(np.float64) / 65535
    n = px.shape[0]
    k = n / 128
    c, a = px[..., 2::-1], px[..., 3]
    if look.get("post") == "glass":
        d = cv2.distanceTransform((a > 0.5).astype(np.uint8), cv2.DIST_L2, 5) / k
        bright = np.clip((c.min(-1) - 0.86) / 0.1, 0, 1)
        y, x = np.mgrid[0:n, 0:n] / k
        top = np.clip((70 - y - 7 * np.sin(x / 128 * np.pi)) / 9, 0, 1) * np.clip((d - 2.2) / 1.6, 0, 1) * (1 - y / 150)
        line = np.exp(-(((d - 2.4) / 0.75) ** 2)) * 0.5
        w = (1 - (1 - 0.34 * top) * (1 - line))[..., None]
        c = c * (1 - w) + w
        rim = (np.exp(-((d / 1.0) ** 2)) * 0.85)[..., None]
        c = c * (1 - rim) + np.array(flat.rgb("#0f4fae")) * rim
        a = a * np.maximum(0.80 + 0.20 * np.exp(-d / 1.6), bright)
    c = c * a[..., None]
    lay = lambda col, cov: (c + np.array(col) * (cov * (1 - a))[..., None], a + cov * (1 - a))
    if look.get("post") == "glow":
        lit = np.clip((px[..., 2] - 0.45) * 2, 0, 1) * px[..., 3]
        g = np.clip(gaussian_filter(lit, 3.2 * k) * 1.1 + gaussian_filter(lit, 1.2 * k) * 0.7, 0, 1)
        tone = flat.rgb(look["glow"])
        c = c + np.array(tone) * (g * a * 0.32)[..., None]
        c, a = lay(tone, np.clip(g * 0.85, 0, 0.8))
    elif look.get("shadow") == "hard":
        c, a = lay((0, 0, 0), S.moved(a, round(3.0 * k), round(2.2 * k)))
    else:
        solid_ = np.clip(px[..., 3], 0, 1)
        for soft, dy, dark in [(2.2, 4.0, 0.30), (0.7, 1.3, 0.22)]:
            c, a = lay((0, 0, 0), S.moved(gaussian_filter(solid_, soft * k), round(dy * k)) * dark)
    out = cv2.resize(np.dstack([c, a]), (size, size), interpolation=cv2.INTER_AREA)
    a = np.clip(out[..., 3], 0, 1)
    c = np.where(a[..., None] > 1e-3, out[..., :3] / np.maximum(a, 1e-3)[..., None], 0)
    return Image.fromarray((np.clip(np.dstack([c, a]), 0, 1) * 255 + 0.5).astype(np.uint8), "RGBA")
