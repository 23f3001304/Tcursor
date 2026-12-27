"""Makes every bundled cursor pack: python build.py <assets folder> <work folder> [pack ...]

Needs numpy, scipy, scikit-image, opencv and Pillow, and Blender for the photographed packs."""
import json
import os

os.environ.setdefault("OPENBLAS_NUM_THREADS", "1")

import sys
import time
from concurrent.futures import ProcessPoolExecutor as Pool

import numpy as np
from PIL import Image

import drawn
import photo
import pixels
import shapes as S
import small
from packs import PHOTO

CLASSIC, GLASS, PLAY, DRAWN, RETRO = "Classic", "Glass and glow", "Playful", "Drawn", "Retro"
FLAT = {
    "default": ("Default", CLASSIC), "macos-clean": ("Clean", CLASSIC), "fluent": ("Fluent", CLASSIC), "mono-dark": ("Mono Dark", CLASSIC),
    "sunrise": ("Sunrise", CLASSIC), "ocean": ("Ocean", CLASSIC), "crystal": ("Crystal", GLASS), "outline": ("Outline", DRAWN), "ink": ("Ink", DRAWN),
}
PIXEL = {"classic-2001": ("Classic 2001", RETRO), "pixel": ("Pixel", RETRO)}
ROUND, PIXEL_ROUND = 30, 40


def picture(name, kind, turn):
    if name in drawn.LOOKS:
        return drawn.plain(name, kind, turn)
    return getattr(drawn, name)(kind, turn)


def tip(im, kind, centre):
    """Where the cursor points, as parts of the sheet: just inside its tip, or its middle."""
    if centre or kind not in ("arrow", "hand"):
        return S.MID[0] / 128, S.MID[1] / 128
    a = np.asarray(im)[..., 3] > 200
    ys, xs = np.nonzero(a)
    n = a.shape[0]
    if kind == "arrow":
        far = xs + ys
        on = far <= far.min() + 1
        return (xs[on].mean() + 0.5) / n + 0.009, (ys[on].mean() + 0.5) / n + 0.009
    on = ys <= ys.min() + 1
    return (xs[on].mean() + 0.5) / n, (ys.min() + 0.5) / n + 0.012


def store(im, name, path):
    if name == "default":
        im.save(path, optimize=True)
    else:
        small.keep(im, path, 2.5 if im.width == S.OUT else 0.0)


def flat_one(job):
    name, kind, turn, size, path = job
    im = picture(name, kind, turn)
    hot = tip(im, kind, name == "crystal")
    store(im.resize((size, size), Image.LANCZOS), name, path)
    return name, kind, hot


def photo_one(job):
    name, kind, raw, size, path = job
    im = photo.finish(name, raw, size)
    store(im, name, path)
    return name, kind, tip(im, kind, False)


def pixel_one(job):
    name, kind, t, size, path = job
    pixels.draw(name, kind, size, t).save(path, optimize=True)
    return name, kind, pixels.hot(name, kind)


def folder(assets, name):
    d = f"{assets}/cursors" if name == "default" else f"{assets}/cursorpacks/{name}"
    os.makedirs(d, exist_ok=True)
    return d


def file_of(name, kind):
    return "pointer.png" if name == "default" and kind == "arrow" else f"{kind}.png"


def main():
    assets, work = sys.argv[1:3]
    names = sys.argv[3:] or [*FLAT, *PIXEL, *PHOTO]
    os.makedirs(work, exist_ok=True)
    start = time.time()
    photos = [n for n in names if n in PHOTO]
    if photos:
        photo.shoot(photos, S.KINDS, work, 768, 128)
        photo.shoot(photos, ["busy"], work, photo.SMALL * 2, 64, frames=True)
    jobs = []
    for n in names:
        d = folder(assets, n)
        still, frame = (lambda k: f"{d}/{file_of(n, k)}"), (lambda i: f"{d}/busy_{i:02}.png")
        if n in PHOTO:
            jobs += [(photo_one, (n, k, f"{work}/{n}-{k}.png", S.OUT, still(k))) for k in S.KINDS]
            jobs += [(photo_one, (n, "busy", f"{work}/{n}-busy-{i:02}.png", photo.SMALL, frame(i))) for i in range(photo.FRAMES)]
        elif n in PIXEL:
            jobs += [(pixel_one, (n, k, 0.0, S.OUT, still(k))) for k in S.KINDS]
            jobs += [(pixel_one, (n, "busy", i / PIXEL_ROUND, photo.SMALL, frame(i))) for i in range(PIXEL_ROUND)]
        else:
            jobs += [(flat_one, (n, k, 0.0, S.OUT, still(k))) for k in S.KINDS]
            if n != "default":
                jobs += [(flat_one, (n, "busy", 360 * i / ROUND, photo.SMALL, frame(i))) for i in range(ROUND)]
    hots = {}
    with Pool(S.WORKERS) as pool:
        for done in [pool.submit(f, a) for f, a in jobs]:
            name, kind, hot = done.result()
            hots.setdefault(name, {})[kind] = [round(float(v), 4) for v in hot]
    for n in names:
        if n == "default":
            print("default", json.dumps(hots[n]))
            continue
        d = folder(assets, n)
        name, category = (PHOTO[n]["name"], PHOTO[n]["category"]) if n in PHOTO else {**FLAT, **PIXEL}[n]
        pack = {"id": n, "name": name, "category": category, "version": 2, "builtin": True, "busy": {"anim": "spin", "fps": 20 if n in PIXEL else 30}}
        if n == "crystal":
            pack["material"] = "glass"
        for file, what in (("pack.json", pack), ("hotspots.json", {k: hots[n][k] for k in S.KINDS})):
            with open(f"{d}/{file}", "w", newline="\n") as f:
                json.dump(what, f, indent=2)
                f.write("\n")
    print(len(jobs), "pictures", round(time.time() - start, 1), "s")


if __name__ == "__main__":
    main()
