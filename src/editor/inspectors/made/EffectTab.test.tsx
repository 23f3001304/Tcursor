// @vitest-environment jsdom
import { act } from "react";
import { expect, it, vi } from "vitest";
import type { EditOp, Look } from "../../../shared/edit";
import { look } from "../../../shared/looks/look.fixture";
import { madeOf, readyFor, readyOf } from "../../../shared/made/recipes";
import type { Made } from "../../../shared/made/types";
import { writeDisclosure } from "../../controls/Controls";
import { editsFor } from "../../shell/shellFixture";
import {
  button,
  choose,
  docWith,
  open,
  ops,
  press,
  slider,
  text,
  type,
  useItemPage,
} from "../parts/itemFixture";

vi.mock("../../../shared/ipc", async (all) => ({
  ...(await all<object>()),
  lookStills: async () => [],
  getSettings: () => Promise.resolve({}),
}));

useItemPage();

const done: EditOp[] = [];
const field = (name: string) => document.querySelector<HTMLElement>(`[aria-label="${name}"]`)!;
const show = async (made?: Made) => {
  done.length = 0;
  writeDisclosure("made-start", true);
  const looks: Look[] = [look("k", "free-text", 1000, 5000, { words: { text: "Hello" }, made })];
  const doc = docWith({ looks });
  const edits = editsFor(doc, { apply: async (op) => (done.push(op), doc), picks: () => ["k"] });
  open({ looks }, ["k"], { edits });
  await act(async () => {});
  choose("Part of the text", "Effect");
};
const ring = { ...madeOf(readyOf("ring-of-words")!), like: "ring-of-words" } as Made;

it("offers the ones that work on words to a text without one", async () => {
  await show();
  expect(text()).toContain("An effect works on the whole text at once");
  const all = readyFor({ look: "free-text" });
  expect(all.length).toBeGreaterThan(5);
  await act(async () => choose("Start from another", all[0].name));
  expect(done).toMatchObject([{ op: "update_look", id: "k", made: { like: all[0].key } }]);
  expect(done[0]).not.toHaveProperty("look");
});

it("has the name, the sliders and the way to take it off", async () => {
  await show(ring);
  expect(slider("Speed")).not.toBeNull();
  type(field("Name of this effect"), "Round and round");
  press("Take it off");
  expect(ops).toEqual([
    { op: "update_look", id: "k", made: { name: "Round and round" } },
    { op: "update_look", id: "k", made: null },
  ]);
});

it("leaves the times and the rest of the text to the other tabs", async () => {
  await show(ring);
  expect(text()).not.toContain("Whole video");
  expect(button("Keep this effect")).toBeDefined();
});
