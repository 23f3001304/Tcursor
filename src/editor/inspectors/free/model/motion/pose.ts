import type { Pose, What } from "../../../../../shared/words/types";
import { REST } from "../../../../../shared/words/words";

export type Unit = "letters" | "turns" | "share" | "signed" | "weight" | "width";
export type PoseNumber = Exclude<keyof Pose, "tone" | "slot">;
export type PoseKey = keyof Pose;

export interface PoseField {
  key: PoseNumber;
  label: string;
  unit: Unit;
  min: number;
  max: number;
  // What it becomes when it is added, so there is something to see at once.
  first: number;
}

const field = (
  key: PoseNumber,
  label: string,
  unit: Unit,
  min: number,
  max: number,
  first: number,
): PoseField => ({ key, label, unit, min, max, first });

export const POSE_FIELDS: readonly PoseField[] = [
  field("alpha", "Visible", "share", 0, 1, 0),
  field("y", "Down", "letters", -4, 4, 0.6),
  field("x", "Across", "letters", -4, 4, -0.6),
  field("z", "Nearer", "letters", -8, 8, 2),
  field("size", "Size", "share", 0, 3, 0.6),
  field("wide", "Stretched wide", "share", 0, 3, 0.4),
  field("tall", "Stretched tall", "share", 0, 3, 1.6),
  field("turn", "Turned", "turns", -360, 360, -20),
  field("flip", "Flipped over", "turns", -180, 180, 80),
  field("spin", "Spun round", "turns", -180, 180, 80),
  field("slant", "Slanted", "turns", -70, 70, 20),
  field("blur", "Blurred", "share", 0, 2, 0.4),
  field("bold", "Thicker", "signed", -1, 1, 0.5),
  field("weight", "Letter weight", "weight", -900, 900, 300),
  field("width", "Letter width", "width", -126, 126, 40),
  field("apart", "Apart", "letters", -1, 3, 0.4),
  field("dust", "Dust", "share", 0, 1, 1),
  field("wrong", "Wrong letters", "share", 0, 1, 1),
  field("room", "Room it takes", "share", 0, 2, 0),
  field("chance", "By chance", "share", 0, 1, 0.5),
];

export const STEP_OF: Record<Unit, number> = {
  letters: 0.05,
  turns: 1,
  share: 0.01,
  signed: 0.01,
  weight: 10,
  width: 1,
};

const plain = (v: number, places: number): string => String(+v.toFixed(places));
export function sayUnit(unit: Unit, v: number): string {
  if (unit === "turns") return `${plain(v, 0)}°`;
  if (unit === "weight") return `${v > 0 ? "+" : ""}${plain(v, 0)}`;
  if (unit === "width") return `${v > 0 ? "+" : ""}${plain(v, 0)}%`;
  return `${Math.round(v * 100)}%`;
}

export const isAt = (pose: Partial<Pose>, key: PoseKey): boolean => (pose[key] ?? REST[key]) !== REST[key];
export const isRest = (pose: Partial<Pose>): boolean =>
  (Object.keys(pose) as PoseKey[]).every((key) => !isAt(pose, key));

type Way = "in" | "out" | "on";
type Words = Partial<Record<PoseKey, (v: number) => string>>;

const sign = (more: string, less: string) => (v: number) => (v > 0 ? more : less);
const size = (more: string, less: string) => (v: number) => (v > 1 ? more : less);
const same = (text: string) => () => text;

const GOES: Words = {
  alpha: (v) => (v > 0 ? `fades to ${Math.round(v * 100)}%` : "fades out"),
  y: sign("sinks", "rises"),
  x: sign("goes right", "goes left"),
  z: sign("comes nearer", "goes far away"),
  size: size("grows", "shrinks"),
  wide: size("stretches wide", "gets narrow"),
  tall: size("stretches tall", "gets flat"),
  turn: same("turns"),
  flip: same("flips over"),
  spin: same("spins round"),
  slant: same("leans over"),
  apart: sign("spreads out", "draws together"),
  blur: same("blurs"),
  dust: same("turns to dust"),
  wrong: same("loses its letters"),
  room: size("takes more room", "lets the line close up"),
  bold: sign("gets thick", "gets thin"),
  weight: sign("gets heavy", "gets light"),
  width: sign("gets wide", "gets tight"),
  tone: same("changes colour"),
};
const COMES: Words = {
  ...GOES,
  alpha: same("fades in"),
  y: sign("rises", "drops in"),
  x: sign("comes from the right", "comes from the left"),
  z: sign("flies in from the front", "comes from far away"),
  size: size("shrinks into place", "grows"),
  wide: same("finds its width"),
  tall: same("finds its height"),
  slant: same("stands up"),
  apart: sign("draws together", "spreads out"),
  blur: same("gets sharp"),
  dust: same("gathers from dust"),
  wrong: same("finds its letters"),
  room: size("lets the line close up", "makes room for itself"),
  bold: sign("gets thinner", "gets thicker"),
  weight: sign("gets lighter", "gets heavier"),
  width: sign("draws in", "widens"),
};

// Cut off at its line, a letter does not only move: it comes out of there, or goes back in.
function throughLine(pose: Partial<Pose>, way: Way): string {
  const y = pose.y ?? 0;
  if (way === "in") return `${y > 0 ? "rises" : y < 0 ? "drops" : "comes"} out of its line`;
  return `${y > 0 ? "sinks" : y < 0 ? "rises" : "goes"} into its line`;
}

const MOST_SAID = 3;
const capital = (text: string): string => text.charAt(0).toUpperCase() + text.slice(1);

// What a movement between rest and this pose looks like, in a few words.
export function sayPose(pose: Partial<Pose>, way: Way): string {
  const words = way === "in" ? COMES : GOES;
  const slot = isAt(pose, "slot");
  const said = (Object.keys(words) as PoseKey[]).flatMap((key) =>
    isAt(pose, key) && !(slot && key === "y") ? words[key]!(Number(pose[key])) : [],
  );
  if (slot) said.unshift(throughLine(pose, way));
  if (!said.length) return way === "on" ? "Comes back to rest" : way === "in" ? "Is there at once" : "Stays";
  const few = said.slice(0, MOST_SAID).join(", ");
  return capital(said.length > MOST_SAID ? `${few} and more` : few);
}

export function withPose(pose: Partial<Pose>, change: Partial<Pose>, without?: PoseKey): Partial<Pose> {
  const next = { ...pose, ...change };
  if (without) delete next[without];
  return next;
}

export const UNIT_OF: Record<What, Unit> = {
  x: "letters",
  y: "letters",
  z: "letters",
  apart: "letters",
  turn: "turns",
  flip: "turns",
  spin: "turns",
  slant: "turns",
  size: "share",
  wide: "share",
  tall: "share",
  alpha: "share",
  blur: "share",
  bold: "share",
  room: "share",
  weight: "weight",
  width: "width",
};
export const MOST_OF: Record<Unit, number> = {
  letters: 2,
  turns: 180,
  share: 1,
  signed: 1,
  weight: 900,
  width: 120,
};
