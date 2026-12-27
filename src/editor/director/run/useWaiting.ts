import { useEffect, useRef } from "react";
import { directorWaiting, type DirectorPlan } from "../../../shared/ipc/director";

// Looks for a plan the user's own Claude left beside the project, when the editor opens and each
// time its window gets the focus.
export function useWaiting(folder: string, found: (plan: DirectorPlan) => void) {
  const at = useRef(found);
  at.current = found;
  useEffect(() => {
    let here = true;
    const look = () =>
      void directorWaiting(folder)
        .then((plan) => here && plan && at.current(plan))
        .catch(() => {});
    look();
    window.addEventListener("focus", look);
    return () => {
      here = false;
      window.removeEventListener("focus", look);
    };
  }, [folder]);
}
