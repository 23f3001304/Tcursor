import type { Accent, Back, Behind, Face, Finish, Ink, Spot, Stuff } from "./kinds/look";
import type { Air, Echo, Mark, Play, Pose, Step, Warp, Wave } from "./kinds/move";
import type { Show } from "./kinds/names";

export type * from "./kinds/look";
export type * from "./kinds/move";
export type * from "./kinds/names";

// What a project keeps: only what is not as usual. `whole` in `words.ts` fills in the rest.
export interface Words {
  text: string;
  face?: Partial<Face>;
  ink?: Partial<Omit<Ink, "finish" | "stuff">> & { finish?: Partial<Finish>[]; stuff?: Partial<Stuff> };
  accent?: Partial<Omit<Accent, "stuff">> & { stuff?: Partial<Stuff> | null };
  back?: Partial<Back>;
  spot?: Partial<Spot>;
  show?: Show;
  from?: Partial<Pose>;
  steps?: Partial<Step>[];
  waves?: Partial<Wave>[];
  play?: Partial<Play>[];
  marks?: Partial<Mark>[];
  warp?: Partial<Warp>;
  air?: Partial<Air>;
  finish?: Partial<Finish>[];
  trail?: number;
  echo?: Partial<Echo>;
  behind?: Partial<Behind>;
  style?: string;
  motion?: string;
}

export interface WholeWords {
  text: string;
  face: Face;
  ink: Ink;
  accent: Accent;
  back: Back;
  spot: Spot;
  show: Show;
  from: Pose;
  steps: Step[];
  waves: Wave[];
  play: Play[];
  marks: Mark[];
  warp: Warp;
  air: Air;
  finish: Finish[];
  trail: number;
  echo: Echo;
  behind: Behind;
  style: string;
  motion: string;
}

type Laid<T> = T extends readonly unknown[]
  ? T | null
  : T extends object
    ? { [K in keyof T]?: Laid<NonNullable<T[K]>> | null } | null
    : T | null;

// A change of a free text. Parts are laid over parts, a list takes the place of the old one, and `null`
// puts something back. `style`, `motion` and `like` bring in a ready-made recipe first.
export type WordsChange = { [K in Exclude<keyof Words, "text">]?: Laid<NonNullable<Words[K]>> } & {
  text?: string;
  like?: string;
};
