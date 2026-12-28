import { useCallback, useEffect, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import type { EditDoc, FilmObject } from "../../../shared/edit";
import {
  OBJECTS_NOW,
  objectsFind,
  objectsStop,
  objectsTidy,
  type ObjectsState,
} from "../../../shared/ipc/objects";
import { useModel } from "../models/models";

export interface Objects {
  found: readonly string[];
  now: ObjectsState["now"];
  trouble: ObjectsState["trouble"];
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
  const ready = useModel("finding")?.state === "ready";
  const told = useRef(0);
  const objects = doc?.objects ?? NONE;
  const latest = useRef(objects);
  latest.current = objects;

  useEvent<ObjectsState>(OBJECTS_NOW, (s) => {
    if (s.folder !== folder) return;
    told.current++;
    setState(s);
  });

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
  }, [folder, open]);

  const had = useRef(false);
  const all = JSON.stringify(objects);
  useEffect(() => {
    if (latest.current.length === 0 && !had.current) return;
    had.current = true;
    void find();
  }, [all, find]);

  // Those that were not found for want of the models are tried again once these have come.
  const trouble = useRef(state.trouble);
  trouble.current = state.trouble;
  const before = useRef(ready);
  useEffect(() => {
    const came = ready && !before.current;
    before.current = ready;
    if (!came) return;
    void (async () => {
      for (const [id] of trouble.current) await find(id);
    })();
  }, [ready, find]);

  return {
    ...state,
    again: (id) => void find(id),
    stop: () => void objectsStop(),
  };
}
