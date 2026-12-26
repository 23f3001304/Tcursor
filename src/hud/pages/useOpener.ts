import { useState } from "react";
import { openProject } from "../../shared/ipc";

const CANNOT_OPEN = "That recording could not be opened. Its folder may have been moved or deleted.";

export function useOpener(onEdit: ((folder: string) => Promise<void>) | undefined) {
  const [err, setErr] = useState<string | null>(null);
  const open = async (folder: string) => {
    try {
      await onEdit?.(folder);
    } catch {
      setErr(CANNOT_OPEN);
    }
  };
  const browse = async () => {
    const folder = await openProject().catch(() => null);
    if (folder) await open(folder);
  };
  return { open, browse, err, clearErr: () => setErr(null) };
}
