import type { LayoutPresetName } from "../../shared/ipc";

export const LAYOUT_NAMES: Record<LayoutPresetName, string> = {
  screen: "Corner",
  camera: "Side by side",
  presenter: "Presenter",
  screen_only: "Screen only",
  camera_only: "Camera only",
};

export const layoutName = (id: string): string => LAYOUT_NAMES[id as LayoutPresetName] ?? "Layout";
