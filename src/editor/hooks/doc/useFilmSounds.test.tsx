// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { EditDoc } from "../../../shared/edit";
import { DOC } from "../../shell/shellFixture";

const asked: string[] = [];
vi.mock("../../../shared/ipc", () => ({
  fileSrc: (p: string) => `url:${p}`,
  filmSounds: async (folder: string) => {
    asked.push(folder);
    return { path: `film_${asked.length}.wav`, waves: { s0: [1, 2] } };
  },
}));
import { useFilmSounds, type FilmAudio } from "./useFilmSounds";

const CLICK = { id: "s0", kind: "click", start_ms: 100, end_ms: 300, layer: 0 };
const WITH: EditDoc = { ...DOC, sounds: [CLICK] };
let film: FilmAudio;
let root: Root;
const Harness = ({ doc }: { doc: EditDoc }) => {
  film = useFilmSounds("C:/rec", doc);
  return null;
};
const show = async (doc: EditDoc, ms = 0) => {
  act(() => root.render(<Harness doc={doc} />));
  await act(() => vi.advanceTimersByTimeAsync(ms));
};

beforeEach(() => {
  (globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
  vi.useFakeTimers();
  asked.length = 0;
  root = createRoot(document.createElement("div"));
});
afterEach(() => {
  act(() => root.unmount());
  vi.useRealTimers();
});

it("asks for nothing while no sound is added, and forgets the file when the last one goes", async () => {
  await show(DOC, 1000);
  expect([asked.length, film.url]).toEqual([0, ""]);
  await show(WITH);
  expect(film).toEqual({ url: "url:film_1.wav", waves: { s0: [1, 2] } });
  await show({ ...WITH, sounds: [] });
  expect(film).toEqual({ url: "", waves: {} });
});

it("mixes once for several changes in a row, and not for a change that nobody hears", async () => {
  await show(WITH);
  for (const start_ms of [200, 300, 400])
    await show({ ...WITH, sounds: [{ ...CLICK, start_ms, end_ms: start_ms + 200 }] }, 50);
  await act(() => vi.advanceTimersByTimeAsync(1000));
  expect(asked.length).toBe(2);
  const now = { ...WITH, sounds: [{ ...CLICK, start_ms: 400, end_ms: 600 }] };
  await show({ ...now, zooms: [], aspect: "square_1x1" }, 1000);
  expect(asked.length).toBe(2);
  await show({ ...now, trim: { in_ms: 50, out_ms: 0 } }, 1000);
  expect([asked.length, film.url]).toEqual([3, "url:film_3.wav"]);
});
