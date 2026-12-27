"""Keeps a picture with 256 colours of its own, which takes a third of the space. `soft` is how far a
little noise spreads the steps between neighbouring colours."""
import cv2
import numpy as np
from PIL import Image
from scipy.spatial import cKDTree


def keep(im, path, soft=0.0):
    px = np.asarray(im.convert("RGBA")).reshape(-1, 4)
    seen = px[:, 3] > 0
    if len(np.unique(px[seen], axis=0)) <= 255:
        colours, where = np.unique(px[seen], axis=0, return_inverse=True)
    else:
        a = px[seen].astype(np.float32)
        flat = np.hstack([a[:, :3] * a[:, 3:] / 255, a[:, 3:]])
        pick = np.random.default_rng(1).choice(len(flat), min(len(flat), 16000), replace=False)
        cv2.setRNGSeed(1)
        _, _, mid = cv2.kmeans(flat[pick], 255, None, (cv2.TERM_CRITERIA_EPS + cv2.TERM_CRITERIA_MAX_ITER, 24, 0.05), 1, cv2.KMEANS_PP_CENTERS)
        flat[:, :3] += np.random.default_rng(2).triangular(-1, 0, 1, (len(flat), 1)) * soft
        where = cKDTree(mid).query(flat)[1]
        colours = np.hstack([mid[:, :3] * 255 / np.maximum(mid[:, 3:], 1), mid[:, 3:]]).clip(0, 255).round().astype(np.uint8)
    index = np.zeros(len(px), np.uint8)
    index[seen] = where.reshape(-1) + 1
    out = Image.fromarray(index.reshape(im.height, im.width), "P")
    table = np.vstack([[0, 0, 0, 0], colours]).astype(np.uint8)
    out.putpalette(table[:, :3].tobytes())
    out.info["transparency"] = table[:, 3].tobytes()
    out.save(path, optimize=True, transparency=table[:, 3].tobytes())
