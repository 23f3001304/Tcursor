import { useState } from "react";
import { newFilm, openProject } from "../../shared/ipc";

const CANNOT_OPEN = "That recording could not be opened. Its folder may have been moved or deleted.";
const CANNOT_BEGIN = "The new film could not be made. There may be no room left on the disk.";

export type Opener = Pick<ReturnType<typeof useOpener>, "open" | "browse" | "begin">;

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
  const begin = async () => {
    const folder = await newFilm().catch(() => null);
    if (folder) await open(folder);
    else setErr(CANNOT_BEGIN);
  };
  return { open, browse, begin, err, clearErr: () => setErr(null) };
}
