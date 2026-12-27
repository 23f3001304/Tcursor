import { act, Fragment, type ComponentType, type ReactNode } from "react";
import { afterEach, beforeEach } from "vitest";
import { createRoot, type Root } from "react-dom/client";
import type { EditDoc, EditOp, EffectRegion, TextItem, Zoom } from "../../../shared/edit";
import type { LayoutPresets, PanelRectDto } from "../../../shared/ipc";
import { writeDisclosure } from "../../controls/Controls";
import { pickedOf } from "../../model/selected";
import { DOC, NO_PICKS, shellProps } from "../../shell/shellFixture";
import type { ShellProps } from "../../shell/shellProps";
import { ItemPage } from "../../shell/item/ItemPage";

export const ZOOM: Zoom = {
  id: "z1",
  start_ms: 1000,
  end_ms: 3600,
  target: "cursor",
  scale: 2.2,
  easing: "smooth",
  easing_out: "smooth",
  zoom_in_ms: 350,
  zoom_out_ms: 450,
  layer: 0,
};
export const FX: EffectRegion = {
  id: "e1",
  kind: "spotlight",
  start_ms: 0,
  end_ms: 2000,
  fade_in_ms: 200,
  fade_out_ms: 200,
  layer: 0,
};
export const TEXT: TextItem = {
  id: "t1",
  start_ms: 1000,
  end_ms: 5000,
  kind: "title",
  text: "Hello",
  sub: null,
  style: "clean",
  pos: "mid_center",
  offset: [0, 0],
  size: "l",
  anim_in: "slide",
  anim_out: "fade",
  in_ms: 1200,
  out_ms: 800,
  easing: "smooth",
};
export const CLICKFX = {
  spotlight: false,
  spotlight_mode: "classic",
  spotlight_dim: 0.7,
  spotlight_radius: 0.15,
  spotlight_feather: 0.08,
  spotlight_tint: [130, 90, 255],
  spotlight_dim_camera: true,
};
export const docWith = (over: Partial<EditDoc>): EditDoc => ({
  ...DOC,
  zooms: [],
  settings: { ...DOC.settings, clickfx: CLICKFX as unknown as EditDoc["settings"]["clickfx"] },
  ...over,
});

const panel = (x: number, alpha = 1): PanelRectDto => ({
  rect: [x, 0, 0.5, 0.5],
  radius: 0,
  alpha,
  ring_px: 0,
  ring_color: [0, 0, 0],
});
const preset = (x: number, screen = 1, cam = 1) => ({
  screen: panel(x, screen),
  cam: panel(x + 0.1, cam),
  arrangement: {
    screen: screen ? { cx: x + 0.25, cy: 0.25, size: 0.5 } : null,
    cam: cam ? { cx: x + 0.35, cy: 0.25, size: 0.5 } : null,
  },
});
export const PRESETS: LayoutPresets = {
  screen: preset(0),
  camera: preset(0.1),
  presenter: preset(0.2),
  screen_only: preset(0.3, 1, 0),
  camera_only: preset(0.4, 0, 1),
  segs: [],
  spans: [],
  inset_w: 0.9,
};

export const ops: EditOp[] = [];
export const DUR = 10_000;
const TUNINGS = ["zoom", "spotlight", "mask", "layout", "cam-move", "cut", "speed", "text", "clip"];
const FREE = [
  "letters",
  "place",
  "warp",
  "colour",
  "surface",
  "accent",
  "behind",
  "echo",
  "look",
  "play",
  "marks",
];
let root: Root, box: HTMLDivElement;

export function useItemPage(): void {
  beforeEach(() => {
    (globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
    for (const id of [...TUNINGS, ...FREE.map((f) => `free-${f}`)]) writeDisclosure(id, true);
    ops.length = 0;
    box = document.body.appendChild(document.createElement("div"));
    root = createRoot(box);
  });
  afterEach(() => {
    act(() => root.unmount());
    box.remove();
  });
}

type More = Omit<Partial<ShellProps>, "picks"> & { picks?: Partial<ShellProps["picks"]> };

export function open(
  over: Partial<EditDoc>,
  ids: string[],
  more: More = {},
  Around: ComponentType<{ children: ReactNode }> = Fragment,
): void {
  const doc = docWith(over);
  const picked = pickedOf(doc, ids)!;
  const applyOp = async (op: EditOp) => {
    ops.push(op);
    return doc;
  };
  const picks = { ...NO_PICKS, picks: ids, picked, onItem: true, ...more.picks };
  const p = shellProps({ doc, dur: DUR, applyOp, layoutPresets: PRESETS, ...more, picks });
  act(() =>
    root.render(
      <Around>
        <ItemPage p={p} picked={picked} />
      </Around>,
    ),
  );
}

export const text = () => box.textContent ?? "";
export const named = <T extends HTMLElement>(name: string) => box.querySelector<T>(`[data-name="${name}"]`);
export const slider = (name: string) =>
  box.querySelector<HTMLElement>(`[role="slider"][aria-label="${name}"]`);
export const shownAt = (name: string) => Number(slider(name)?.getAttribute("aria-valuenow"));
const cards = (group: string) => [
  ...box.querySelectorAll<HTMLElement>(
    `[aria-label="${group}"] [role="radio"], [data-name="${group}"] [role="radio"]`,
  ),
];
const nameOf = (el: HTMLElement) =>
  el.getAttribute("aria-label") ?? (el.querySelector(".e-card-name") ?? el).textContent ?? "";
export const lit = (group: string) =>
  [...new Set(cards(group))].filter((el) => el.getAttribute("aria-checked") === "true").map(nameOf);
export const button = (name: string) =>
  [...box.querySelectorAll("button")].find((b) => (b.textContent || b.getAttribute("aria-label")) === name);

export const press = (name: string) => act(() => button(name)!.click());
export const choose = (group: string, name: string) =>
  act(() =>
    cards(group)
      .find((el) => nameOf(el) === name)!
      .click(),
  );
export const flip = (name: string) =>
  act(() => named(name)!.querySelector<HTMLElement>('[role="switch"]')!.click());
export const key = (name: string, k: string) =>
  act(() => void slider(name)!.dispatchEvent(new KeyboardEvent("keydown", { key: k, bubbles: true })));

const setter = (el: HTMLElement) =>
  Object.getOwnPropertyDescriptor(Object.getPrototypeOf(el) as object, "value")!.set!;
export function type(el: HTMLElement, value: string, leave = true): void {
  act(() => el.focus());
  act(() => {
    setter(el).call(el, value);
    el.dispatchEvent(new Event("input", { bubbles: true }));
  });
  if (leave) act(() => el.blur());
}
export const setTime = (name: string, value: string) => type(named(name)!.querySelector("input")!, value);
export function fromPicker(name: string, option: string): void {
  act(() => box.querySelector<HTMLElement>(`button[aria-label="${name}"]`)!.click());
  act(() => {
    const all = [...document.querySelectorAll<HTMLElement>('[role="option"]')];
    all.find((o) => o.textContent === option)!.click();
  });
}
