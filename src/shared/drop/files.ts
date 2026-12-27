type Dragged = Pick<DragEvent, "dataTransfer">;

export const hasFiles = (e: Dragged): boolean => !!e.dataTransfer?.types.includes("Files");

// A file that is dropped where nothing takes it would open in place of the whole app.
export function guardDrops(on: Window): void {
  const stop = (e: DragEvent) => {
    if (e.defaultPrevented || !hasFiles(e)) return;
    e.preventDefault();
    e.dataTransfer!.dropEffect = "none";
  };
  on.addEventListener("dragover", stop);
  on.addEventListener("drop", stop);
}
