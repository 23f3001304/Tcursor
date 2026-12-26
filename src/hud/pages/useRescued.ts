import { useEffect, useState } from "react";
import { recoverTakes } from "../../shared/ipc";
import type { Said } from "../card/Note";

export function useRescued(open: (folder: string) => void, showAll: () => void) {
  const [folders, setFolders] = useState<string[]>([]);
  useEffect(() => {
    // No "still mounted" check: the answer comes once, so a remount must not throw it away.
    recoverTakes()
      .then((found) => found.length > 0 && setFolders(found))
      .catch(() => {});
  }, []);
  const clear = () => setFolders([]);
  const one = folders.length === 1;
  const note: Said | null =
    folders.length === 0
      ? null
      : {
          text: one
            ? "Your last recording was cut off, but it is saved."
            : `${folders.length} recordings were cut off, but they are saved.`,
          onOpen: () => {
            clear();
            if (one) open(folders[0]);
            else showAll();
          },
        };
  return { note, clear };
}
