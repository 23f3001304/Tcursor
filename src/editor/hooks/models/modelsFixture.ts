import type { ModelKey, ModelLine, Models } from "../../../shared/ipc/models";

const SIZES: Record<ModelKey, number> = {
  finding: 175_645_706,
  "captions-tiny-en": 78_589_813,
  "captions-base-en": 148_849_309,
  "captions-small-en": 488_499_299,
  "captions-base": 148_836_563,
  pictures: 5_386_000_000,
  voices: 146_000_000,
  expressive: 2_817_055_200,
  models: 4_180_000_000,
  eyes: 4_689_153_079,
  "eyes-large": 8_308_627_159,
};

let nth = 0;

// Everything there is to download, none of it there but what is said.
export const models = (
  over: Partial<Record<ModelKey, Partial<ModelLine>>> = {},
  rest: Partial<Models> = {},
): Models => ({
  nth: ++nth,
  packs: (Object.keys(SIZES) as ModelKey[]).map((key) => ({
    key,
    bytes: SIZES[key],
    have: over[key]?.state === "ready" ? SIZES[key] : 0,
    state: "missing",
    why: "",
    ...over[key],
  })),
  folder: "C:/Users/me/AppData/Roaming/TCursor/models",
  free: 148_000_000_000,
  card: { all: 16376, free: 13500 },
  moving: false,
  why: "",
  ...rest,
});
