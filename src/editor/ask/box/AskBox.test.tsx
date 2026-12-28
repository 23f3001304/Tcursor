// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { AiError } from "../../../shared/aiRun";
import { NO_PLAN, shellProps } from "../../shell/shellFixture";
import { PLAN, STATUS } from "../../director/way/aiFixture";
import { rowsOfPlan } from "../../director/plan/steps";
import { AskBox } from "./AskBox";

vi.mock("@tauri-apps/api/core", () => ({ invoke: async () => STATUS, convertFileSrc: (s: string) => s }));

let root: Root, at: HTMLDivElement;
const ask = vi.fn();
const openAi = vi.fn();
const show = (plan: Partial<typeof NO_PLAN> = {}) =>
  act(async () => root.render(<AskBox p={shellProps({ ask, openAi, plan: { ...NO_PLAN, ...plan } })} />));
const field = () => at.querySelector<HTMLInputElement>("#e-ask")!;
const row = (name: string) =>
  [...at.querySelectorAll<HTMLButtonElement>(".e-menu-row")].find((b) => b.textContent!.includes(name))!;
const press = async (name: string) => {
  await act(async () => field().focus());
  await act(async () => row(name).click());
};

beforeEach(() => {
  (globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
  ask.mockClear();
  openAi.mockClear();
  at = document.body.appendChild(document.createElement("div"));
  root = createRoot(at);
});
afterEach(() => {
  act(() => root.unmount());
  at.remove();
});

it("is empty again after an idea that was done at once", async () => {
  await show();
  await press("Zoom in where I click");
  expect(ask).toHaveBeenCalledWith("Zoom in where I click");
  expect(field().value).toBe("");
});

it("shows the question while the AI looks, and is empty after the answer", async () => {
  await show();
  ask.mockImplementation(() => root.render(<AskBox p={shellProps({ ask, plan: LOOKING })} />));
  await press("Tidy it up");
  expect(field().value).toBe("Tidy it up");
  await show();
  expect(field().value).toBe("");
});

const named = (name: string) =>
  [...at.querySelectorAll<HTMLButtonElement>("button")].find((b) => b.textContent === name)!;

it("names the AI at the foot of the list, with the way to change it", async () => {
  await show();
  await act(async () => field().focus());
  expect(at.querySelector("footer")!.textContent).toContain("Claude Opus 5.6");
  await act(async () => named("Change").click());
  expect(openAi).toHaveBeenCalled();
});

it("tells what is sent before anything is, and waits for a yes", async () => {
  const [agree, quietDown] = [vi.fn(async () => {}), vi.fn()];
  await show({ needs: { what: "agree", text: "Make a tutorial" }, agree, quietDown });
  expect(at.textContent).toContain("are sent to Anthropic");
  await act(async () => named("Not now").click());
  expect([quietDown.mock.calls.length, agree.mock.calls.length]).toEqual([1, 0]);
  await act(async () => named("Agree and start").click());
  expect(agree).toHaveBeenCalled();
});

it("gives the words for the user's own Claude", async () => {
  await show({ needs: { what: "own", text: "Make a tutorial" } });
  expect(at.querySelector("textarea")!.value).toBe(
    "Open my recording “p” in TCursor and edit it. Make a tutorial",
  );
});

it("leads to the settings when the key does not work", async () => {
  await show({ error: new AiError("key", "Anthropic did not accept the key.") });
  expect(at.textContent).toContain("Anthropic did not accept the key.");
  await act(async () => named("Settings").click());
  expect(openAi).toHaveBeenCalled();
});

it("lists what the AI is doing, with a way to stop it", async () => {
  const stop = vi.fn();
  await show({ phase: "asking", doing: ["Watching the recording", "Adding a title"], stop });
  expect([...at.querySelectorAll("ol li")].map((l) => l.textContent)).toEqual([
    "Watching the recording",
    "Adding a title",
  ]);
  await act(async () => named("Stop").click());
  expect(stop).toHaveBeenCalled();
});

it("shows each step with its reason, to look at, switch off, keep or discard", async () => {
  const [look, flip, keep, drop] = [vi.fn(), vi.fn(), vi.fn(async () => {}), vi.fn()];
  const rows = rowsOfPlan(PLAN);
  await show({ rows, note: PLAN.note, look, flip, keep, drop });
  expect(at.querySelector("h3")!.textContent).toBe(PLAN.note);
  const [first] = at.querySelectorAll("li");
  expect(first.textContent).toContain("Closer to the board you click");
  await act(async () => first.querySelector<HTMLButtonElement>("[title='Show me']")!.click());
  await act(async () => first.querySelector<HTMLButtonElement>("[role=switch]")!.click());
  await act(async () => named("Keep all").click());
  await act(async () => named("Discard").click());
  expect([look.mock.calls[0][0], flip.mock.calls[0][0]]).toEqual([rows[0], "s1"]);
  expect([keep.mock.calls.length, drop.mock.calls.length]).toEqual([1, 1]);
  await show({ rows, skipped: new Set(["s1"]) });
  expect(named("Keep")).toBeTruthy();
});

const LOOKING = { ...NO_PLAN, phase: "asking" as const };

it("shows the sketch of the film while the AI works, and all of its pages when it is pressed", async () => {
  const sketch = ["data:image/jpeg;base64,one", "data:image/jpeg;base64,two"];
  await show({ ...LOOKING, doing: ["Sketching the film"], sketch });
  const small = at.querySelector<HTMLButtonElement>(".e-sketch")!;
  expect(small.querySelector("img")!.src).toBe(sketch[0]);
  await act(async () => small.click());
  expect(document.querySelectorAll(".e-sketch-pages img")).toHaveLength(2);
});
