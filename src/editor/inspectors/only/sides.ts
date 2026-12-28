import type { Side } from "../../model/objects";

export interface SideOption {
  value: Side;
  label: string;
  title: string;
}

// What an effect can be for. Words and drawings stand somewhere rather than changing something, a change from one
// clip to the next leaves something out, and a spotlight has no other half.
export const EFFECT: SideOption[] = [
  { value: "all", label: "Everything", title: "Works on the whole picture" },
  { value: "one", label: "One object", title: "Works on one thing and leaves the rest as it is" },
  { value: "rest", label: "All but one", title: "Leaves one thing as it is and works on the rest" },
];
export const WORDS: SideOption[] = [
  { value: "all", label: "In front", title: "Stands in front of everything" },
  { value: "rest", label: "Behind one", title: "Goes behind one thing, which covers a part of it" },
  { value: "one", label: "Inside one", title: "Can only be seen where that thing is" },
];
export const CUT: SideOption[] = [
  { value: "all", label: "Everything", title: "The whole picture changes over" },
  { value: "one", label: "One object", title: "Only one thing changes over, the rest is cut" },
  { value: "rest", label: "All but one", title: "One thing stays while everything else changes over" },
];
export const LIGHT: SideOption[] = [
  { value: "all", label: "The pointer", title: "The light follows your pointer" },
  { value: "one", label: "One object", title: "The light stays on one thing" },
];
