import { useCallback, useMemo, useState, type SetStateAction } from "react";
import type { EditDoc } from "../../../shared/edit";
import { pickedOf, type Picked } from "../../model/selected";
import { readSection, writeSection, type Section } from "../../shell/side/sections";

export type PickedFrom = "line" | "stage" | "list";

const NONE: string[] = [];

export function usePicks(doc: EditDoc | null) {
  const [state, setState] = useState<{ ids: string[]; from: PickedFrom }>({ ids: NONE, from: "line" });
  const [section, setSection] = useState<Section>(readSection);
  const picked: Picked | null = useMemo(() => (doc ? pickedOf(doc, state.ids) : null), [doc, state.ids]);
  const picks = state.ids;
  const sel = picks.length === 1 ? picks[0] : null;

  const pick = useCallback((ids: readonly string[], from: PickedFrom = "line") => {
    setState((s) =>
      s.from === from && s.ids.length === ids.length && s.ids.every((id, i) => id === ids[i])
        ? s
        : { ids: ids.length ? [...ids] : NONE, from },
    );
  }, []);
  const setSel = useCallback((v: SetStateAction<string | null>) => {
    setState((s) => {
      const was = s.ids.length === 1 ? s.ids[0] : null;
      const next = typeof v === "function" ? v(was) : v;
      if (next === was && s.ids.length < 2) return s;
      return { ids: next === null ? NONE : [next], from: "line" };
    });
  }, []);
  const openSection = useCallback((id: Section) => {
    writeSection(id);
    setSection(id);
  }, []);
  const openItem = useCallback(() => setState((s) => (s.from === "list" ? { ...s, from: "line" } : s)), []);

  const onItem = picked !== null && state.from !== "list";
  return { picks, sel, from: state.from, picked, pick, setSel, section, onItem, openSection, openItem };
}

export type Picks = ReturnType<typeof usePicks>;
