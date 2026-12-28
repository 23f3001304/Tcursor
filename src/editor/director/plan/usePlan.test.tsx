// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { AiStatus, DirectorPlan } from "../../../shared/ipc/director";
import type { EditDoc } from "../../../shared/edit";
import { DOC } from "../../shell/shellFixture";
import { PLAN, STATUS } from "../way/aiFixture";
import { usePlan, type Plan } from "./usePlan";

const rust = vi.hoisted(() => ({
  invoke: vi.fn(),
  heard: null as null | ((e: { payload: unknown }) => void),
}));
vi.mock("@tauri-apps/api/core", () => ({ invoke: rust.invoke, convertFileSrc: (s: string) => s }));
vi.mock("@tauri-apps/api/event", () => ({
  listen: async (name: string, f: (e: { payload: unknown }) => void) => {
    if (name === "director-now") rust.heard = f;
    return () => {};
  },
}));

const AFTER = { ...DOC, zooms: [] } as EditDoc;
let status: AiStatus, waiting: DirectorPlan | null, run: () => Promise<unknown>;
let root: Root, plan: Plan;
const [record, setDoc, say, goTo] = [vi.fn(), vi.fn(), vi.fn(), vi.fn()];
const docRef = { current: DOC as EditDoc | null };
const calls = (name: string) => rust.invoke.mock.calls.filter(([n]) => n === name).map(([, a]) => a);

function Host() {
  plan = usePlan({
    folder: "C:/takes/Boards",
    docRef,
    time: () => 1200.4,
    picks: () => ["z1"],
    letGo: () => {},
    enqueue: (fn) => fn(),
    record,
    setDoc,
    bumpRev: () => {},
    goTo,
    sweep: () => {},
    tidy: async () => ({ zooms: [], quiet: [] }),
    say,
  });
  return null;
}
const open = () => act(async () => root.render(<Host />));
const ask = (text = "Make a launch video") => act(async () => void plan.ask(text));

beforeEach(() => {
  (globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
  vi.clearAllMocks();
  [status, waiting, run] = [STATUS, null, async () => PLAN];
  docRef.current = DOC;
  rust.invoke.mockImplementation(async (name: string, a: { change: Partial<AiStatus> }) => {
    switch (name) {
      case "director_status":
        return status;
      case "director_choose":
        return (status = { ...status, ...a.change });
      case "director_run":
        return run();
      case "director_waiting":
        return waiting;
      case "director_keep":
        return { doc: AFTER, lost: ["A light over the title"] };
      case "ai_propose":
        return { proposals: [], note: "From here." };
    }
  });
  root = createRoot(document.createElement("div"));
});
afterEach(() => act(() => root.unmount()));

// The status is remembered for the whole window, so each test sets its own first.
const be = async (next: Partial<AiStatus>) => {
  status = { ...STATUS, ...next };
  const { loadAi } = await import("../way/aiWay");
  await loadAi();
};

it("sends nothing before the user agreed, and goes on once they did", async () => {
  await be({ agreed: false });
  await open();
  await ask();
  expect(plan.needs).toEqual({ what: "agree", text: "Make a launch video" });
  expect(calls("director_run")).toEqual([]);
  await act(() => plan.agree());
  expect(calls("director_choose")).toEqual([{ change: { agreed: true } }]);
  const wish = { text: "Make a launch video", at_ms: 1200, selected: ["z1"] };
  expect(calls("director_run")).toEqual([{ folder: "C:/takes/Boards", ask: wish }]);
  expect([plan.needs, plan.rows?.length, plan.note]).toEqual([null, 2, PLAN.note]);
});

it("tells what it is doing for this recording, and nothing of another", async () => {
  await be({});
  let answer = (_: unknown) => {};
  run = () => new Promise((r) => (answer = r));
  await open();
  await ask();
  const now = (folder: string, line: string) => act(async () => rust.heard!({ payload: { folder, line } }));
  await now("C:/takes/Boards", "Watching the recording");
  await now("C:/takes/Boards", "Watching the recording");
  await now("C:/takes/Other", "Cutting");
  await now("C:/takes/Boards", "Adding a title");
  expect(plan.doing).toEqual(["Watching the recording", "Adding a title"]);
  await act(async () => plan.stop());
  expect([plan.phase, calls("director_stop").length]).toEqual(["stopping", 1]);
  await act(async () => answer({ ...PLAN, note: "Stopped. These steps were ready." }));
  expect([plan.phase, plan.rows?.length, plan.doing]).toEqual(["", 2, []]);
});

it("says nothing about an error when the user stopped it, and ends it with the editor", async () => {
  await be({});
  run = () => Promise.reject({ kind: "stopped", message: "Stopped." });
  await open();
  await ask();
  expect([plan.phase, plan.error]).toEqual(["", null]);
  run = () => new Promise(() => {});
  await ask();
  await act(async () => root.render(null));
  expect(calls("director_stop")).toEqual([{ folder: "C:/takes/Boards" }]);
});

it("keeps what is switched on as one step to undo and names what no longer fits", async () => {
  await be({});
  await open();
  await ask();
  act(() => plan.flip("s1"));
  expect(plan.hints.map((b) => b.id)).toEqual(["hint-t1", "hint-l1"]);
  act(() => plan.look(plan.rows![0]));
  expect(goTo).toHaveBeenCalledWith(4000);
  await act(() => plan.keep());
  expect(calls("director_keep")).toEqual([{ folder: "C:/takes/Boards", plan: PLAN, off: ["s1"] }]);
  expect(record.mock.calls).toEqual([[DOC]]);
  expect([docRef.current, plan.rows]).toEqual([AFTER, null]);
  expect(say).toHaveBeenCalledWith("Left out, it no longer fits: A light over the title");
});

it("finds a plan from the user's own Claude when the window gets the focus", async () => {
  await open();
  expect(plan.rows).toBeNull();
  waiting = PLAN;
  await act(async () => void window.dispatchEvent(new Event("focus")));
  expect(plan.rows).toHaveLength(2);
  act(() => plan.flip("s2"));
  await act(async () => void window.dispatchEvent(new Event("focus")));
  expect(plan.skipped.has("s2")).toBe(true);
  await act(async () => plan.drop());
  expect(calls("director_drop_waiting")).toEqual([{ folder: "C:/takes/Boards" }]);
  expect(plan.rows).toBeNull();
});

it("asks the AI on this computer only when it is chosen", async () => {
  await be({ way: "local", agreed: false, key: false });
  await open();
  await ask();
  expect([calls("ai_propose").length, calls("director_run").length]).toEqual([1, 0]);
  expect(plan.note).toBe("From here.");
});
