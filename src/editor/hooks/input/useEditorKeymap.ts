import { useEffect, useRef } from "react";
import { resolveKeyAction, type KeyAction, type TargetLike } from "../../model/keymap";

export type KeyJobs = Record<Exclude<KeyAction, null>, (big: boolean) => void>;

export interface KeymapState {
  hasSel: boolean;
  modalOpen: boolean;
  shortcutsOpen: boolean;
}

const NOWHERE: TargetLike = { tagName: "", role: null, isContentEditable: false };

function focused(): TargetLike {
  const el = document.activeElement as HTMLElement | null;
  if (!el) return NOWHERE;
  const { tagName } = el;
  const quiet = el instanceof HTMLInputElement && (el.type === "checkbox" || el.type === "radio");
  return {
    tagName: quiet ? "BUTTON" : tagName,
    role: el.getAttribute("role"),
    isContentEditable: el.isContentEditable === true,
  };
}

export function useEditorKeymap(jobs: KeyJobs, state: KeymapState): void {
  const at = useRef({ jobs, state });
  at.current = { jobs, state };
  useEffect(() => {
    const down = (e: KeyboardEvent) => {
      if (e.defaultPrevented) return;
      const { jobs, state } = at.current;
      const action = resolveKeyAction(e, { ...state, target: focused() });
      if (!action) return;
      e.preventDefault();
      jobs[action](e.shiftKey);
    };
    window.addEventListener("keydown", down);
    return () => window.removeEventListener("keydown", down);
  }, []);
}
