import type { Act, DemoStep } from "../../shared/ipc/demo";

type Side = "right" | "left" | "down" | "up";

interface Kind {
  value: Act;
  label: string;
  // What stands in the empty fields. A kind without one has no such field.
  on?: string;
  text?: string;
}

export const KINDS: Kind[] = [
  { value: "click", label: "Click", on: "Name on the page" },
  { value: "type", label: "Type", on: "Name of the field", text: "Words" },
  { value: "press", label: "Press a key", text: "Enter" },
  { value: "scroll", label: "Scroll to", on: "Name on the page" },
  { value: "hover", label: "Point at", on: "Name on the page" },
  { value: "drag", label: "Drag", on: "Name on the page" },
  { value: "wait", label: "Wait" },
  { value: "open", label: "Go to", text: "Another address of this site" },
];

export const KEYS = [
  "Enter",
  "Escape",
  "Tab",
  "Backspace",
  "ArrowUp",
  "ArrowDown",
  "ArrowLeft",
  "ArrowRight",
  "PageDown",
  "PageUp",
].map((value) => ({ value, label: value.replace(/([a-z])([A-Z])/g, "$1 $2") }));

const FAR = 0.25;
export const SIDES: { value: Side; label: string; by: [number, number] }[] = [
  { value: "right", label: "Right", by: [FAR, 0] },
  { value: "left", label: "Left", by: [-FAR, 0] },
  { value: "down", label: "Down", by: [0, FAR] },
  { value: "up", label: "Up", by: [0, -FAR] },
];

export const kindOf = (act: Act) => KINDS.find((k) => k.value === act);

export function sideOf([x, y]: [number, number]): Side {
  if (Math.abs(x) >= Math.abs(y)) return x < 0 ? "left" : "right";
  return y < 0 ? "up" : "down";
}

// The same step as another act. The name it had stays when the new act has one too.
export function as(act: Act, was?: DemoStep): DemoStep {
  const on = kindOf(act)?.on ? { on: was?.on ?? "" } : {};
  if (act === "wait") return { do: act, secs: 1 };
  if (act === "press") return { do: act, text: "Enter" };
  if (act === "type") return { do: act, ...on, text: was?.text ?? "" };
  if (act === "open") return { do: act, text: "" };
  return act === "drag" ? { do: act, ...on, by: [FAR, 0] } : { do: act, ...on };
}

export const complete = (s: DemoStep) => {
  const kind = kindOf(s.do);
  return (!kind?.on || Boolean(s.on?.trim())) && (!kind?.text || Boolean(s.text?.trim()));
};
