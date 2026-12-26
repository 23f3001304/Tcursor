// @vitest-environment jsdom
import { expect, it, vi } from "vitest";
import type { Caption } from "../../../shared/edit";
import { button, open, ops, press, text, useItemPage } from "../parts/itemFixture";

const word = (start_ms: number, end_ms: number, t: string) => ({ start_ms, end_ms, text: t });
const captions: Caption[] = [
  {
    id: "c1",
    start_ms: 0,
    end_ms: 2000,
    text: "hello there",
    words: [word(0, 900, "hello"), word(900, 2000, "there")],
  },
  { id: "c2", start_ms: 2000, end_ms: 3000, text: "you", words: [] },
];
useItemPage();

it("splits before a word and joins with the next one", () => {
  open({ captions }, ["c1"]);
  press("there");
  press("Join with the next one");
  expect(ops).toEqual([
    { op: "split_caption", id: "c1", at_ms: 900 },
    { op: "merge_captions", id: "c1" },
  ]);
});

it("has nothing to join after the last one, and nowhere to split a single word", () => {
  open({ captions }, ["c2"]);
  expect(button("Join with the next one")!.disabled).toBe(true);
  expect(text()).not.toContain("Split before a word");
});

it("leads to the page of every caption", () => {
  const openSection = vi.fn();
  open({ captions }, ["c1"], { picks: { openSection } });
  press("Look and all captions");
  expect(openSection).toHaveBeenCalledWith("captions");
});
