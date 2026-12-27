"""Every bundled pack: how it is called, where it is listed and what it is made of."""
import characters
import shapes as S

PUFF, FLATPUFF = ("puff", 0.95, 9.0), ("puff", 0.62, 9.0)
PLATE, SHEET = ("slab", 2.6, 1.2), ("slab", 0.9, 0.35)
GLASS = {"Roughness": 0.04, "Coat Weight": 1.0, "Coat Roughness": 0.02, "Subsurface Weight": 0.7, "Subsurface Scale": 14.0}
VINYL = {"Roughness": 0.30, "Coat Weight": 0.6, "Coat Roughness": 0.08, "Subsurface Weight": 0.25, "Subsurface Scale": 5.0}
PAPER = {"Roughness": 0.95, "Specular IOR Level": 0.1, "grain": (0.55, 0.35)}
FUR = {"Base Color": "#ffe6c8", "Roughness": 0.9, "Subsurface Weight": 0.4, "Subsurface Scale": 5.0, "Sheen Weight": 0.6, "Sheen Roughness": 0.5, "Specular IOR Level": 0.1, "grain": (0.16, 0.5)}
PADS = {"Base Color": "#ff8f9f", "Roughness": 0.42, "Subsurface Weight": 0.4, "Subsurface Scale": 4.0}
DARK = {"Base Color": "#0d0e12", "Roughness": 0.6, "Specular IOR Level": 0.2}


def part(mask, body, grow, z, mat, crease=(), still=False):
    return dict(mask=mask, body=body, grow=grow, z=z, mat=mat, crease=crease, still=still)


def solid(pointer, *layers):
    """Parts that all follow the master shape: (body, grow, z, mat)."""
    def parts(kind):
        mask = S.shape(kind, pointer)[0]
        lines = S.hand_lines() if kind == "hand" else ()
        return [part(mask, b, g, z, m, lines if b[0] == "puff" else ()) for b, g, z, m in layers]
    return parts


def paper(kind):
    mask = S.shape(kind)[0]
    top = mask
    if kind == "hand":
        import flat
        top = mask & (flat.lines(S.hand_lines(), 5.2) < 0.5)
    tones = [("#fbf7ee", 5.6, -3.2, mask), ("#f0563f", 3.0, 0.0, mask), ("#ffb52e", 0.4, 3.2, top)]
    return [part(m, SHEET, g, z, {**PAPER, "Base Color": c}) for c, g, z, m in tones]


def cat(kind):
    m = characters.cat(kind)
    if kind == "busy":
        wool = lambda way: {"Base Color": "#ff8f9f", "Roughness": 0.85, "Sheen Weight": 0.5, "bands": (0.085, 0.9, "#cf4a63", way)}
        ball = [part(m["ball"], ("wrap", 0.72, 40.0, way, off, half, lift), 1.0, 0, wool(way)) for way, off, half, lift in ((38, -9, 15, 0.10), (-52, 5, 12, 0.22))]
        return [part(m["thread"], ("puff", 0.9, 5.0), 1.0, -6, {"Base Color": "#ff8f9f", "Roughness": 0.85}, still=True), part(m["ball"], ("puff", 0.72, 40.0), 1.0, 0, wool(-8)), *ball]
    if kind == "ibeam":
        ginger = {**FUR, "Base Color": "#ef9a55"}
        return [part(m["fur"], PUFF, 3.0, 0, FUR), part(m["ends"], PUFF, 3.0, 0.7, ginger)]
    small = kind.startswith("resize") or kind == "move"
    return [part(m["fur"], PUFF, 1.5 if not small else 2.4, 0, FUR), part(m["pads"], ("puff", 0.7, 6.0), 0.6 if not small else 0.8, 9.0 if not small else 7.0, PADS)]


def glove(kind):
    m = characters.glove(kind)
    white = {**VINYL, "Base Color": "#fbfbf8", "Roughness": 0.45}
    whole = m["white"]
    for k in ("cuff", "gold"):
        whole = whole | m.get(k, False)
    out = [part(whole, PLATE, 5.4, -9, DARK, still=kind == "busy")]
    if kind == "busy":
        out += [part(m["gold"], PUFF, 1.0, 0, {"Base Color": "#ffc34d", "Metallic": 1.0, "Roughness": 0.2}, still=True), part(m["white"], ("puff", 0.35, 6.0), 1.0, 0, white, still=True)]
        out += [part(m["ink"], ("slab", 0.6, 0.3), 0.0, 9, DARK, still=True), part(m["hand"], ("slab", 0.8, 0.4), 0.0, 11, {"Base Color": "#e5402f", "Roughness": 0.4})]
        return out
    out += [part(m["white"], FLATPUFF, 1.6, 0, white)]
    if "cuff" in m:
        out += [part(m["cuff"], PUFF, 1.2, 3, {**VINYL, "Base Color": "#e5402f"}), part(m["ink"], ("slab", 0.6, 0.3), 0.0, 11, DARK)]
    return out


PHOTO = {
    "chrome": dict(name="Chrome", category="Glass and glow", room="metal", parts=solid("dart", (PUFF, 4.0, 0, {"Base Color": "#f4f6fa", "Metallic": 1.0, "Roughness": 0.05}))),
    "gold": dict(name="Gold", category="Glass and glow", room="metal", power=1.1, parts=solid("arrow", (PUFF, 4.0, 0, {"Base Color": "#ffbf4d", "Metallic": 1.0, "Roughness": 0.12}))),
    "aero-glass": dict(name="Aero Glass", category="Glass and glow", power=1.25, post="glass", parts=solid("arrow", (PUFF, 4.0, 0, {**GLASS, "ramp": ["#8fd3ff", "#3aa6ff", "#1f7df0"], "rim": ("#0a49b8", 3.0)}))),
    "gradient-glass": dict(name="Gradient Glass", category="Glass and glow", parts=solid("dart", (PUFF, 4.0, 0, {**GLASS, "ramp": ["#5df5cf", "#12a8f5", "#0a4fd8"]}))),
    "neon": dict(name="Neon", category="Glass and glow", power=0.35, post="glow", glow="#ff2f6d",
                 parts=solid("arrow", (PLATE, 5.8, -3.0, {"Base Color": "#0b0d16", "Roughness": 0.25}), (("tube", 1.9, 0.0), 2.4, 2.0, {"Base Color": "#000000", "Emission Color": "#ffd3df", "glow": 1.0, "rim": ("#ff1a5c", 0.42), "rims": ["Emission Color"], "Roughness": 0.3}))),
    "clay": dict(name="Clay", category="Playful", room="day", parts=solid("arrow", (PUFF, 4.0, 0, {"Base Color": "#ff7f5c", "Roughness": 0.68, "Subsurface Weight": 0.2, "Subsurface Scale": 4.0, "Specular IOR Level": 0.4, "grain": (0.10, 0.8)}))),
    "cartoon": dict(name="Cartoon", category="Playful", shadow="hard", parts=solid("arrow", (PLATE, 6.0, -9, DARK), (PUFF, 2.4, 0, {**VINYL, "ramp": ["#ffe14a", "#ffc21f", "#ff9f12"]}))),
    "cat": dict(name="Cat", category="Playful", room="day", power=0.85, parts=cat),
    "glove": dict(name="Glove", category="Playful", room="day", power=0.95, parts=glove),
    "paper": dict(name="Paper", category="Drawn", room="day", power=0.95, parts=paper),
}
