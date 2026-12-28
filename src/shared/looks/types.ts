import type { Art, ArtChange } from "../art/types";
import type { Made, MadeChange } from "../made/types";
import type { Only } from "../objects/types";
import type { Words, WordsChange } from "../words/types";

export type Rect4 = [number, number, number, number];

export type LookValue = number | string;

// How the words of a ready-made look are moved from where they usually are. `at` is in parts of the picture,
// `turn` in degrees, and 1 is as usual for `size`, `alpha` and `light`. Without `dark` and `soft` the picture
// behind the words does what the look wants.
export interface Stand {
  at?: [number, number];
  size?: number;
  turn?: number;
  alpha?: number;
  light?: number;
  dark?: number;
  soft?: number;
}

export interface Look {
  id: string;
  look: string;
  start_ms: number;
  end_ms: number;
  whole: boolean;
  strength: number;
  set?: Record<string, LookValue>;
  rect?: Rect4;
  parts?: Rect4[];
  stills?: number[];
  words?: Words;
  made?: Made;
  art?: Art;
  stand?: Stand;
  only?: Only;
  layer: number;
}

export interface LookChange {
  look?: string;
  start_ms?: number;
  end_ms?: number;
  whole?: boolean;
  strength?: number;
  set?: Record<string, LookValue | null>;
  rect?: Rect4 | null;
  parts?: Rect4[];
  stills?: number[];
  words?: WordsChange;
  made?: MadeChange | null;
  art?: ArtChange;
  stand?: { [K in keyof Stand]?: Stand[K] | null } | null;
  only?: Only | null;
  layer?: number;
}
