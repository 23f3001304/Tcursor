// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { EditDoc } from "../../../shared/edit";
import type { ObjectsState } from "../../../shared/ipc/objects";
import { models } from "../models/modelsFixture";
import { useObjects, type Objects } from "./useObjects";

type See = (e: { payload: unknown }) => void;
const { events, ipc } = vi.hoisted(() => ({
  events: new Map<string, See>(),
  ipc: { find: vi.fn(), tidy: vi.fn(), models: vi.fn(), stop: vi.fn() },
}));
vi.mock("@tauri-apps/api/event", () => ({
  listen: async (name: string, see: See) => {
    events.set(name, see);
    return () => events.delete(name);
  },
}));
vi.mock("../../../shared/ipc/objects", () => ({
  OBJECTS_NOW: "objects-now",
  objectsFind: ipc.find,
  objectsTidy: ipc.tidy,
  objectsStop: ipc.stop,
}));
vi.mock("../../../shared/ipc/models", () => ({
  modelsAll: ipc.models,
  onModels: async (heard: (all: unknown) => void) =>
    void events.set("models-now", ({ payload }) => heard(payload)),
  onModelsFar: async () => {},
}));

const FOLDER = "C:/p";
const state = (over: Partial<ObjectsState>): ObjectsState => ({
  folder: FOLDER,
  found: [],
  now: null,
  trouble: [],
  ...over,
});
const doc = (...ids: string[]) => ({ objects: ids.map((id) => ({ id })) }) as unknown as EditDoc;
const tell = (name: string, payload: unknown) => act(() => events.get(name)!({ payload }));

let root: Root;
let o: Objects;
function Probe({ d }: { d: EditDoc | null }) {
  o = useObjects(FOLDER, d);
  return null;
}
const show = (d: EditDoc | null) => act(async () => root.render(<Probe d={d} />));

beforeEach(() => {
  (globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
  vi.clearAllMocks();
  events.delete("objects-now");
  ipc.find.mockResolvedValue(state({}));
  ipc.tidy.mockResolvedValue(undefined);
  ipc.models.mockResolvedValue(models());
  root = createRoot(document.createElement("div"));
});
afterEach(() => act(() => root.unmount()));

describe("the objects of the open project", () => {
  it("are looked for when they change, and only then", async () => {
    await show(null);
    await show(doc());
    expect(ipc.find).not.toHaveBeenCalled();
    await show(doc("o1"));
    await show(doc("o1"));
    expect(ipc.find).toHaveBeenCalledTimes(1);
    await show(doc());
    expect(ipc.find).toHaveBeenCalledTimes(2);
  });

  it("tell how far they are, but not those of another project", async () => {
    await show(doc("o1"));
    const now = { id: "o1", line: "Following it", part: 0.4 };
    tell("objects-now", state({ now }));
    expect(o.now).toEqual(now);
    tell("objects-now", { ...state({ found: ["o9"] }), folder: "C:/other" });
    expect(o.found).toEqual([]);
    tell("objects-now", state({ found: ["o1"] }));
    expect(o.found).toEqual(["o1"]);
  });

  it("does not go back to an answer that is older than what was told", async () => {
    let answer: (s: ObjectsState) => void = () => {};
    ipc.find.mockReturnValue(new Promise((done) => (answer = done)));
    await show(doc("o1"));
    tell("objects-now", state({ found: ["o1"] }));
    await act(async () => answer(state({})));
    expect(o.found).toEqual(["o1"]);
  });

  it("are tried again once the models have come, and only then", async () => {
    ipc.find.mockResolvedValue(state({ trouble: [["o1", "The models are not here."]] }));
    await show(doc("o1"));
    await act(async () => events.get("models-now")!({ payload: models({ finding: { state: "fetching" } }) }));
    expect(ipc.find).toHaveBeenCalledTimes(1);
    await act(async () => events.get("models-now")!({ payload: models({ finding: { state: "ready" } }) }));
    expect(ipc.find).toHaveBeenCalledTimes(2);
    expect(ipc.find).toHaveBeenLastCalledWith(FOLDER, [{ id: "o1" }], "o1");
  });
});
