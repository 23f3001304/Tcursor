// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { EditOp } from "../../../shared/edit";
import { whole } from "../../../shared/words/words";
import { heldGraphic } from "../graphics/heldGraphic";
import { heldWords } from "../words/heldWords";
import type { WordBox } from "../words/useWordBoxes";
import type { Held } from "./held";
import { PickedFrame } from "./PickedFrame";

const box: WordBox = {
  id: "k",
  layer: 0,
  w: whole({ text: "Hello", face: { size: 0.1 } }),
  ground: { at: [0, 0], size: [1000, 500] },
  room: { half: [0.2, 0.05], size: 0.1 },
};
let root: Root, at: HTMLDivElement;
let ops: EditOp[];
let show: (all: Held[]) => void;
const onWords = vi.fn();

beforeEach(() => {
  (globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
  vi.useFakeTimers();
  ops = [];
  at = document.body.appendChild(document.createElement("div"));
  at.className = "e-canvas";
  at.getBoundingClientRect = () => ({ left: 0, top: 0, width: 1000, height: 500 }) as DOMRect;
  root = createRoot(at);
  const onApply = async (op: EditOp) => (ops.push(op), null);
  const p = { sel: "k", onApply, onWords };
  show = (all) => act(() => root.render(<PickedFrame all={all} canvas={[1000, 500]} p={p} />));
  show([heldWords(box)]);
});
afterEach(() => {
  act(() => root.unmount());
  at.remove();
  vi.useRealTimers();
});

const frame = () => at.querySelector<HTMLElement>(".e-wordbox")!;
const send = (to: EventTarget, type: string, x: number, y: number, more: MouseEventInit = {}) =>
  act(() => {
    to.dispatchEvent(new MouseEvent(type, { bubbles: true, clientX: x, clientY: y, button: 0, ...more }));
  });

const graphic = heldGraphic({
  id: "k",
  layer: 0,
  stand: undefined,
  ground: { at: [0, 0], size: [1000, 500] },
  area: [0.1, 0.4, 0.3, 0.6],
  page: [1000, 500],
});

const room = () => {
  const { left, top, width, height } = frame().style;
  return [left, top, width, height].map((v) => Math.round(parseFloat(v)));
};

describe("the frame of a graphic", () => {
  beforeEach(() => {
    act(() => root.render(null));
    show([graphic]);
  });

  it("stands around its parts and moves all of it", () => {
    expect(room()).toEqual([10, 40, 20, 20]);
    send(frame(), "pointerdown", 200, 250);
    send(window, "pointermove", 300, 300, { altKey: true });
    expect(room()[0]).toBe(20);
    send(window, "pointerup", 300, 300);
    expect(ops).toEqual([{ op: "update_look", id: "k", stand: { at: [0.1, 0.1] } }]);
  });

  it("grows around its own middle, not around the middle of the picture", () => {
    send(at.querySelector(".br")!, "pointerdown", 300, 300);
    send(window, "pointermove", 400, 350);
    expect(room()).toEqual([0, 30, 40, 40]);
    send(window, "pointerup", 400, 350);
    expect(ops).toEqual([{ op: "update_look", id: "k", stand: { size: 2, at: [0.3, 0] } }]);
  });
});

describe("the frame of a free text", () => {
  it("stands around the words", () => {
    const { left, top, width, height } = frame().style;
    expect([left, top, width, height]).toEqual(["30%", "45%", "40%", "10%"]);
  });

  it("follows the pointer at once and changes the words when it is let go", async () => {
    send(frame(), "pointerdown", 500, 250);
    send(window, "pointermove", 501, 250);
    expect(ops).toEqual([]);
    send(window, "pointermove", 560, 310, { altKey: true });
    expect(frame().style.left).toBe("36%");
    expect(ops).toEqual([]);
    send(window, "pointerup", 560, 310);
    expect(ops).toEqual([{ op: "update_look", id: "k", words: { spot: { at: [0.56, 0.62] } } }]);
  });

  it("changes the size at a corner and says it", () => {
    send(at.querySelector(".br")!, "pointerdown", 700, 275);
    send(window, "pointermove", 900, 300);
    expect(at.querySelector(".e-tag")!.textContent).toBe("20%");
    send(window, "pointerup", 900, 300);
    expect(ops).toMatchObject([{ words: { face: { size: 0.2 } } }]);
  });

  it("turns at the handle above", () => {
    send(at.querySelector(".turn")!, "pointerdown", 500, 200);
    send(window, "pointermove", 549, 251);
    expect(frame().style.rotate).toBe("90deg");
  });

  it("goes to the words with a double click", () => {
    send(frame(), "click", 500, 250, { detail: 1 });
    expect(onWords).not.toHaveBeenCalled();
    send(frame(), "click", 500, 250, { detail: 2 });
    expect(onWords).toHaveBeenCalled();
  });
});
