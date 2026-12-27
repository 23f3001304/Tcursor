import { useState, type DragEvent } from "react";
import { hasFiles } from "../../../../shared/drop/files";

// Makes an area take files from the desktop. `over` is true while some are held above it.
export function useFileDrop(take: (files: File[]) => void) {
  const [over, setOver] = useState(false);
  const bind = {
    onDragOver: (e: DragEvent) => {
      if (!hasFiles(e)) return;
      e.preventDefault();
      e.dataTransfer.dropEffect = "copy";
      setOver(true);
    },
    onDragLeave: (e: DragEvent) => {
      if (!e.currentTarget.contains(e.relatedTarget as Node | null)) setOver(false);
    },
    onDrop: (e: DragEvent) => {
      if (!hasFiles(e)) return;
      e.preventDefault();
      setOver(false);
      take([...e.dataTransfer.files]);
    },
  };
  return { over, bind };
}
