import { useEffect } from "react";
import { editLost } from "../../../shared/ipc";
import type { Notice } from "../../stage/StageNotice";

const LOST = {
  title: "Your edits could not be read",
  text: "The recording is fine and opens without them. The old edits are kept in its folder as edit.json.corrupt.",
  button: "Continue",
};

export function useLostEdits(folder: string, opened: boolean, setNotice: (n: Notice | null) => void) {
  useEffect(() => {
    if (!opened) return;
    let live = true;
    editLost(folder)
      .then((lost) => {
        if (live && lost) setNotice({ ...LOST, onRetry: () => setNotice(null) });
      })
      .catch(() => {});
    return () => {
      live = false;
    };
  }, [folder, opened, setNotice]);
}
