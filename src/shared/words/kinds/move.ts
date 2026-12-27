import type { Hex } from "../tone";
import type { Around, By, Ease, Formula, Order, WaveShape, What, Who } from "./names";

export interface Pose {
  x: number;
  y: number;
  z: number;
  turn: number;
  flip: number;
  spin: number;
  size: number;
  wide: number;
  tall: number;
  slant: number;
  alpha: number;
  blur: number;
  bold: number;
  weight: number;
  width: number;
  apart: number;
  dust: number;
  wrong: number;
  tone: Hex | null;
  chance: number;
  slot: boolean;
}

export interface Step {
  at: number;
  end: boolean;
  secs: number;
  spread: number;
  to: Partial<Pose>;
  by: By;
  order: Order;
  ease: Ease;
  who: Who;
  around: Around;
}

export interface Wave {
  what: What;
  much: number;
  secs: number;
  lag: number;
  shape: WaveShape;
  by: By;
  who: Who;
  around: Around;
}

export type PlayPart = What | "dust" | "wrong";

export type Play = Record<PlayPart, Formula> & {
  by: By;
  who: Who;
  around: Around;
  slot: boolean;
};

export interface Warp {
  x: Formula;
  y: Formula;
}

export interface Air {
  tones: Hex[];
  tone: Formula;
  much: Formula;
  light: boolean;
  front: boolean;
}

export interface Echo {
  many: number;
  x: number;
  y: number;
  z: number;
  lag: number;
  fade: number;
  both: boolean;
  hollow: boolean;
}
