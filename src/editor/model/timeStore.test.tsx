// @vitest-environment jsdom
import { act } from "react";
import { createRoot } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { createTimeStore, TimeProvider, useTimeMs, useTimeOf } from "./timeStore";

let box: HTMLDivElement;
beforeEach(() => {
  (globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
  box = document.createElement("div");
  document.body.appendChild(box);
});
afterEach(() => box.remove());

describe("createTimeStore", () => {
  it("keeps the live ref in step with the store and skips a repeated value", () => {
    const s = createTimeStore(10);
    let calls = 0;
    const off = s.subscribe(() => calls++);
    s.set(10);
    s.set(40);
    expect([s.get(), s.ref.current, calls]).toEqual([40, 40, 1]);
    off();
    s.set(50);
    expect(calls).toBe(1);
  });
});

describe("useTimeOf", () => {
  it("renders again only when the value it reads changes, unlike useTimeMs", () => {
    const s = createTimeStore(0);
    let second = 0;
    let every = 0;
    const Second = () => {
      second++;
      return <i>{useTimeOf((ms) => Math.floor(ms / 1000))}</i>;
    };
    const Every = () => {
      every++;
      return <b>{useTimeMs()}</b>;
    };
    const root = createRoot(box);
    act(() =>
      root.render(
        <TimeProvider value={s}>
          <Second />
          <Every />
        </TimeProvider>,
      ),
    );
    act(() => s.set(400));
    act(() => s.set(900));
    expect([second, every]).toEqual([1, 3]);
    act(() => s.set(1200));
    expect(second).toBe(2);
    expect(box.textContent).toBe("11200");
    act(() => root.unmount());
  });
});
