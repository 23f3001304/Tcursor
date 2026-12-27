import type { LookChange } from "../../../shared/looks/types";
import type { SnapTol } from "../arrange/arrangeMath";
import type { Pt } from "../words/drag/frameMath";

// Where a thing stands on the canvas, in its pixels, and by how many degrees it is turned.
export interface Pose {
  middle: Pt;
  half: Pt;
  turn: number;
}

export interface Changed {
  pose: Pose;
  change: LookChange;
}

// Something on the picture that can be moved, sized and turned by its frame.
export interface Held extends Pose {
  id: string;
  layer: number;
  title: string;
  // How large it is, 1 being as usual.
  size: number;
  // What the picture snaps to, in pixels: all of it, or the window.
  ground: { at: Pt; size: Pt };
  moved: (by: Pt, snap: SnapTol | null) => Changed & { guideX: number | null; guideY: number | null };
  grown: (by: number) => Changed & { size: number };
  turned: (turn: number) => Changed;
}
