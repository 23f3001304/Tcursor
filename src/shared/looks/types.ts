import type { Made, MadeChange } from "../made/types";
import type { Words, WordsChange } from "../words/types";

export type Rect4 = [number, number, number, number];

export type LookValue = number | string;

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
  layer?: number;
}
