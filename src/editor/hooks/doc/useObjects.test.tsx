// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { EditDoc } from "../../../shared/edit";
import type { Busy, Models, ObjectsState } from "../../../shared/ipc/objects";
import { useObjects, type Objects } from "./useObjects";

type See = (e: { payload: unknown }) => void;
const { events, ipc } = vi.hoisted(() => ({
  events: new Map<string, See>(),
  ipc: { remove: vi.fn(), find: vi.fn(), tidy: vi.fn(), models: vi.fn(), fetch: vi.fn(), stop: vi.fn() },
}));
vi.mock("@tauri-apps/api/event", () => ({
  listen: async (name: string, see: See) => {
    events.set(name, see);
    return () => events.delete(name);
  },
}));
vi.mock("../../../shared/ipc/objects", () => ({
  OBJECTS_NOW: "objects-now",
  OBJECTS_FETCH: "objects-fetch",
  objectsFind: ipc.find,
  objectsTidy: ipc.tidy,
  objectsModels: ipc.models,
  objectsFetch: ipc.fetch,
  objectsRemove: ipc.remove,
  objectsFetchStop: ipc.stop,
  objectsStop: ipc.stop,
}));

const FOLDER = "C:/p";
const state = (over: Partial<ObjectsState>): ObjectsState => ({
  folder: FOLDER,
  found: [],
  now: null,
  trouble: [],
  ...over,
});
const none: Models = { there: false, size: "176 MB", left: null };
const doc = (...ids: string[]) => ({ objects: ids.map((id) => ({ id })) }) as unknown as EditDoc;
const tell = (name: string, payload: ObjectsState | Busy) => act(() => events.get(name)!({ payload }));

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
  events.clear();
  ipc.find.mockResolvedValue(state({}));
  ipc.tidy.mockResolvedValue(undefined);
  ipc.models.mockResolvedValue(none);
  root = createRoot(document.createElement("div"));
});
afterEach(() => act(() => root.unmount()));

describe("the objects of the open project", () => {
  it("are looked for when they change, and only then", async () => {
    await show(null);
    expect(ipc.models).not.toHaveBeenCalled();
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

  it("are tried again once the models have been fetched", async () => {
    ipc.find.mockResolvedValue(state({ trouble: [["o1", "The models are not here."]] }));
    await show(doc("o1"));
    ipc.fetch.mockResolvedValue({ ...none, there: true });
    await act(async () => o.fetch());
    expect(o.models?.there).toBe(true);
    expect(o.fetching).toBeNull();
    expect(ipc.find).toHaveBeenLastCalledWith(FOLDER, [{ id: "o1" }], "o1");
  });

  it("know that the models are gone, or why they are not", async () => {
    ipc.models.mockResolvedValue({ ...none, there: true });
    await show(doc());
    ipc.remove.mockRejectedValue("They are in use.");
    await act(async () => o.remove());
    expect([o.models?.there, o.fetchWhy]).toEqual([true, "They are in use."]);
    ipc.remove.mockResolvedValue(none);
    await act(async () => o.remove());
    expect([o.models?.there, o.fetchWhy]).toEqual([false, ""]);
  });

  it("say why the models could not be fetched", async () => {
    await show(doc());
    ipc.fetch.mockRejectedValue("There is no connection.");
    await act(async () => o.fetch());
    expect(o.fetchWhy).toBe("There is no connection.");
  });
});
