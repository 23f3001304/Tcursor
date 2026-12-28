import type { MakeStatus } from "../../../shared/ipc/make";

export const READY: MakeStatus = {
  pictures: "here",
  models: "off",
  voices: "windows",
  keys: [],
  no_picture: null,
  no_model: "Making 3D models is not switched on.",
  card: { all: 16376, free: 13500 },
};

export const EMPTY: MakeStatus = {
  ...READY,
  no_picture: "Making pictures is not set up yet.",
};
