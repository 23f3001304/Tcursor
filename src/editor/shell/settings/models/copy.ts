import type { ModelKey } from "../../../../shared/ipc/models";
import type { Mark } from "../../glyphs/Glyph";

// What each download is called. INVARIANT: every key that Rust knows is in here, which a test over there checks.
export const NAMES: Record<ModelKey, { name: string; card?: number }> = {
  finding: { name: "Finding people and things" },
  "captions-base-en": { name: "English" },
  "captions-tiny-en": { name: "English, quicker" },
  "captions-small-en": { name: "English, more exact" },
  "captions-base": { name: "Any language" },
  pictures: { name: "Pictures", card: 6 },
  voices: { name: "Five English voices" },
  expressive: { name: "Nine expressive voices", card: 6 },
  models: { name: "3D models", card: 8 },
  eyes: { name: "Smaller", card: 8 },
  "eyes-large": { name: "Larger, sees more", card: 16 },
};

export interface ModelGroup {
  title: string;
  say: string;
  tile: Mark;
  of: ModelKey[];
}

export const GROUPS: ModelGroup[] = [
  {
    title: "Finding people and things",
    say: "Cuts a person or a thing out of the recording, so that an effect or a graphic belongs to it alone.",
    tile: "point-out",
    of: ["finding"],
  },
  {
    title: "Captions",
    say: "Writes down what you say. One of these is enough.",
    tile: "captions",
    of: ["captions-base-en", "captions-tiny-en", "captions-small-en", "captions-base"],
  },
  {
    title: "Pictures",
    say: "Paints what you describe, and cuts things out of photos.",
    tile: "graphics",
    of: ["pictures"],
  },
  {
    title: "Voices",
    say: "Says what you write. The expressive ones speak ten languages and do as you tell them, such as calm and close.",
    tile: "voice",
    of: ["voices", "expressive"],
  },
  {
    title: "3D models",
    say: "An experiment. Turns a picture of one thing into a model you can turn. A part of it, DINOv3, comes under the licence of Meta.",
    tile: "depth",
    of: ["models"],
  },
  {
    title: "Filming demos by itself",
    say: "Lets TCursor look at a page and click through it for you. One of these is enough.",
    tile: "cursor",
    of: ["eyes", "eyes-large"],
  },
];

export function size(bytes: number): string {
  if (bytes >= 950e6) return `${(bytes / 1e9).toFixed(1)} GB`;
  return `${Math.ceil(bytes / 1e6)} MB`;
}

export const gb = (mib: number) => `${(mib / 1024).toFixed(1).replace(".0", "")} GB`;

// Cards say a little less than what is written on their box.
export const tooSmall = (key: ModelKey, card: { all: number } | null | undefined): boolean =>
  !!card && card.all < (NAMES[key].card ?? 0) * 1024 * 0.92;
