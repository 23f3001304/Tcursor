# Makes the two small Google Sans Flex files in src-tauri/assets/fonts from the npm package
# @fontsource-variable/google-sans-flex (SIL Open Font License). Needs fontTools and brotli.
# Usage: python tools/fonts/flex.py
from io import BytesIO
from pathlib import Path

from fontTools import merge
from fontTools.ttLib import TTFont, newTable
from fontTools.ttLib.tables._k_e_r_n import KernTable_format_0
from fontTools.varLib.instancer import instantiateVariableFont

ROOT = Path(__file__).resolve().parents[2]
FROM = ROOT / "node_modules/@fontsource-variable/google-sans-flex/files"
TO = ROOT / "src-tauri/assets/fonts"
SETS = ["latin", "latin-ext", "vietnamese"]
WEIGHTS = {"Medium": 500, "Bold": 760}
KEEP = {"GlyphOrder", "head", "hhea", "maxp", "OS/2", "hmtx", "cmap", "loca", "glyf", "name", "post", "kern"}


# The kerning of the 'kern' feature as plain pairs: the engine reads the old 'kern' table only.
def pairs(font):
    out = {}
    gpos = font["GPOS"].table
    looks = {i for f in gpos.FeatureList.FeatureRecord if f.FeatureTag == "kern" for i in f.Feature.LookupListIndex}
    names = font.getGlyphOrder()
    for i in sorted(looks):
        done = {}
        for sub in gpos.LookupList.Lookup[i].SubTable:
            sub = getattr(sub, "ExtSubTable", sub)
            if sub.LookupType != 2:
                continue
            for n, left in enumerate(sub.Coverage.glyphs):
                if sub.Format == 1:
                    for r in sub.PairSet[n].PairValueRecord:
                        done.setdefault((left, r.SecondGlyph), getattr(r.Value1, "XAdvance", 0) if r.Value1 else 0)
                    continue
                row = sub.Class1Record[sub.ClassDef1.classDefs.get(left, 0)].Class2Record
                for right in names:
                    v = row[sub.ClassDef2.classDefs.get(right, 0)].Value1
                    done.setdefault((left, right), getattr(v, "XAdvance", 0) if v else 0)
        for k, v in done.items():
            out[k] = out.get(k, 0) + v
    return out


def kern_table(all_pairs, upm):
    worth = sorted((k, v) for k, v in all_pairs.items() if abs(v) >= upm * 0.01)
    table = newTable("kern")
    table.version, table.kernTables = 0, []
    for at in range(0, len(worth), 10000):
        part = KernTable_format_0()
        part.version, part.format, part.coverage, part.tupleIndex, part.apple = 0, 0, 1, None, False
        part.kernTable = dict(worth[at : at + 10000])
        table.kernTables.append(part)
    return table


for name, weight in WEIGHTS.items():
    files, kerning, seen = [], {}, set()
    for part in SETS:
        font = TTFont(FROM / f"google-sans-flex-{part}-wght-normal.woff2")
        font = instantiateVariableFont(font, {"wght": weight})
        kerning.update(pairs(font))
        for tag in ("GPOS", "GSUB", "GDEF", "BASE", "STAT", "gasp", "prep", "DSIG"):
            if tag in font:
                del font[tag]
        cmap = font["cmap"]
        for t in cmap.tables:
            t.cmap = {k: v for k, v in t.cmap.items() if k not in seen}
        seen |= set(font.getBestCmap())
        font.flavor = None
        raw = BytesIO()
        font.save(raw)
        raw.seek(0)
        files.append(raw)
    font = merge.Merger().merge(files)
    kept = set(font.getGlyphOrder())
    font["kern"] = kern_table({k: v for k, v in kerning.items() if set(k) <= kept}, font["head"].unitsPerEm)
    for tag in [t for t in font.keys() if t not in KEEP]:
        del font[tag]
    font["post"].formatType = 3.0
    font["OS/2"].usWeightClass = weight
    font["name"].names = [n for n in font["name"].names if n.nameID in (0, 1, 13, 14)]
    path = TO / f"GoogleSansFlex-{name}.ttf"
    font.save(path)
    print(path.name, path.stat().st_size, len(font.getGlyphOrder()), sum(len(t.kernTable) for t in font["kern"].kernTables))
