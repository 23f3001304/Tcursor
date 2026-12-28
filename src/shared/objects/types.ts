import type { Rect4 } from "../looks/types";

export type ObjectKind = "box" | "thing" | "person";

// One thing of the recording that has a name, so that an effect can be for it alone. Places are shares of the picture
// it is in, times are those of the recording, and `round` is in pixels of a picture 1080 high.
export interface FilmObject {
  id: string;
  name: string;
  of: "screen" | "cam";
  kind: ObjectKind;
  at_ms: number;
  rect?: Rect4;
  // x, y, and 1 for a place on it or 0 for one that is not.
  points?: [number, number, number][];
  round?: number;
  start_ms: number;
  end_ms: number;
}

export type ObjectChange = Partial<Omit<FilmObject, "id" | "rect">> & {
  rect?: Rect4 | null;
};

// An effect for one object, or with `rest` for everything but it. `soft`, `grow` and `reach` are in pixels of a
// picture 1080 high.
export interface Only {
  object: string;
  rest?: boolean;
  soft?: number;
  grow?: number;
  reach?: number;
}
