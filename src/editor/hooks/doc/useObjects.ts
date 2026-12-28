import { useCallback, useEffect, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import type { EditDoc, FilmObject } from "../../../shared/edit";
import {
  OBJECTS_FETCH,
  OBJECTS_NOW,
  objectsFetch,
  objectsFetchStop,
  objectsFind,
  objectsModels,
  objectsRemove,
  objectsStop,
  objectsTidy,
  type Busy,
  type Models,
  type ObjectsState,
} from "../../../shared/ipc/objects";

export interface Objects {
  found: readonly string[];
  now: ObjectsState["now"];
  trouble: ObjectsState["trouble"];
  models: Models | null;
  fetching: Busy | null;
  fetchWhy: string;
  fetch: () => void;
  stopFetch: () => void;
  remove: () => void;
  again: (id: string) => void;
  stop: () => void;
}

const NONE: readonly FilmObject[] = [];
const REST: Omit<ObjectsState, "folder"> = { found: [], now: null, trouble: [] };

function useEvent<T>(name: string, see: (v: T) => void) {
  const latest = useRef(see);
  latest.current = see;
  useEffect(() => {
    let live = true;
    const off = listen<T>(name, (e) => live && latest.current(e.payload));
    return () => {
      live = false;
      void off.then((stop) => stop());
    };
  }, [name]);
}

// Has the shapes of the objects found, beside everything else, and says how far that is.
export function useObjects(folder: string, doc: EditDoc | null): Objects {
  const [state, setState] = useState(REST);
  const [models, setModels] = useState<Models | null>(null);
  const [fetching, setFetching] = useState<Busy | null>(null);
  const [fetchWhy, setFetchWhy] = useState("");
  const told = useRef(0);
  const objects = doc?.objects ?? NONE;
  const latest = useRef(objects);
  latest.current = objects;

  useEvent<ObjectsState>(OBJECTS_NOW, (s) => {
    if (s.folder !== folder) return;
    told.current++;
    setState(s);
  });
  useEvent<Busy>(OBJECTS_FETCH, setFetching);

  const find = useCallback(
    async (again: string | null = null) => {
      const before = told.current;
      const s = await objectsFind(folder, latest.current, again).catch(() => null);
      // INVARIANT: an event that came in the meantime knows more than this answer.
      if (s && told.current === before) setState(s);
    },
    [folder],
  );

  const open = doc !== null;
  useEffect(() => {
    if (!open) return;
    if (latest.current.length) void objectsTidy(folder, latest.current).catch(() => {});
    void objectsModels()
      .then(setModels)
      .catch(() => {});
  }, [folder, open]);

  const had = useRef(false);
  const all = JSON.stringify(objects);
  useEffect(() => {
    if (latest.current.length === 0 && !had.current) return;
    had.current = true;
    void find();
  }, [all, find]);

  const fetch = useCallback(() => {
    setFetchWhy("");
    setFetching({ line: "", part: 0 });
    objectsFetch()
      .then(async (m) => {
        setModels(m);
        if (m.there) for (const [id] of state.trouble) await find(id);
      })
      .catch((e: unknown) => setFetchWhy(String(e)))
      .finally(() => setFetching(null));
  }, [find, state.trouble]);

  const remove = useCallback(() => {
    setFetchWhy("");
    objectsRemove()
      .then(setModels)
      .catch((e: unknown) => setFetchWhy(String(e)));
  }, []);

  return {
    ...state,
    models,
    fetching,
    fetchWhy,
    fetch,
    stopFetch: () => void objectsFetchStop(),
    remove,
    again: (id) => void find(id),
    stop: () => void objectsStop(),
  };
}
