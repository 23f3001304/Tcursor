import { GRAPHIC, GRAPHIC_GROUPS, GRAPHICS, type ReadyGraphic } from "../../../shared/art/ready";
import { fileSrc } from "../../../shared/ipc";
import type { Asset } from "../../../shared/ipc/graphics";
import type { Thing } from "./things";

const ASSET_MS = 5000;

const base = { id: "look", mark: "graphics", kind: "look", look: GRAPHIC } as const;

export const graphicThing = (g: ReadyGraphic): Thing => ({
  ...base,
  name: g.name,
  hint: GRAPHIC_GROUPS.find((o) => o.key === g.group)!.name,
  words: `${g.say} graphic infographic`,
  len: Math.round(g.secs * 1000),
  art: { like: g.key },
});

export const ASSET_KIND: Record<Asset["kind"], string> = {
  picture: "Picture",
  moving: "Moving picture",
  drawing: "Drawing",
  model: "3D model",
};

export const assetThing = (a: Asset): Thing => ({
  ...base,
  name: a.name,
  hint: ASSET_KIND[a.kind],
  words: `${ASSET_KIND[a.kind]} asset yours`,
  len: ASSET_MS,
  art: { like: a.id },
  pic: a.thumb ? fileSrc(a.thumb) : undefined,
});

export const GRAPHIC_THINGS: readonly Thing[] = GRAPHICS.map(graphicThing);
