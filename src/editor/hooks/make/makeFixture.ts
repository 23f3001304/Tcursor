import type { MakeStatus } from "../../../shared/ipc/make";

export const READY: MakeStatus = {
  pictures: "here",
  models: "off",
  voices: "windows",
  folder: "C:/Users/me/AppData/Roaming/TCursor/TCursor making",
  keys: [],
  packs: [
    { key: "pictures", size: "5.4 GB", left: "", begun: true, busy: false },
    { key: "models", size: "4.2 GB", left: "4.2 GB", begun: false, busy: false },
    { key: "voices", size: "146 MB", left: "146 MB", begun: false, busy: false },
    { key: "expressive", size: "2.8 GB", left: "2.8 GB", begun: false, busy: false },
  ],
  no_picture: null,
  no_model: "Making 3D models is not switched on.",
  card: { all: 16376, free: 13500 },
};

export const EMPTY: MakeStatus = {
  ...READY,
  packs: READY.packs.map((p) => ({ ...p, left: p.size, begun: false })),
  no_picture: "Making pictures is not set up yet.",
};
