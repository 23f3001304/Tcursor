import type { MakeStatus } from "../../../shared/ipc/make";

export const READY: MakeStatus = {
  pictures: "here",
  models: "off",
  folder: "C:/Users/me/AppData/Roaming/TCursor/TCursor making",
  keys: [],
  packs: [
    { key: "pictures", size: "5.4 GB", left: "", begun: true, busy: false },
    { key: "models", size: "4.2 GB", left: "4.2 GB", begun: false, busy: false },
  ],
  no_picture: null,
  no_model: "Making 3D models is not switched on.",
};

export const EMPTY: MakeStatus = {
  ...READY,
  packs: READY.packs.map((p) => ({ ...p, left: p.size, begun: false })),
  no_picture: "Making pictures is not set up yet.",
};
