// @vitest-environment jsdom
import { act } from "react";
import { createRoot } from "react-dom/client";
import { expect, it, vi } from "vitest";
import { useFilmSound } from "./useFilmSound";

it("follows the film while it stands still, starts with it, and goes on with a new mix", () => {
  (globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
  const el = { currentTime: 0, play: vi.fn(() => Promise.resolve()), pause: vi.fn() };
  const ref = { current: el as unknown as HTMLAudioElement };
  const Harness = (p: { playing: boolean; outMs: number; src: string }) => {
    useFilmSound(ref, { ...p, muted: false, volume: 0.5 });
    return null;
  };
  const root = createRoot(document.createElement("div"));
  const show = (playing: boolean, outMs: number, src = "a.wav") =>
    act(() => root.render(<Harness playing={playing} outMs={outMs} src={src} />));
  show(false, 4000);
  expect([el.currentTime, ref.current.volume]).toEqual([4, 0.5]);
  show(false, 7000);
  expect([el.currentTime, el.play.mock.calls.length]).toEqual([7, 0]);
  show(true, 7000);
  expect(el.play).toHaveBeenCalledTimes(1);
  el.currentTime = 7.4;
  show(true, 7500);
  expect(el.currentTime).toBe(7.4);
  show(true, 7600, "b.wav");
  expect([el.currentTime, el.play.mock.calls.length]).toEqual([7.6, 2]);
  show(false, 7600, "b.wav");
  expect(el.pause).toHaveBeenCalled();
  act(() => root.unmount());
});
