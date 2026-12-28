import { useState } from "react";
import { IconArrowsMaximize } from "@tabler/icons-react";
import { Sheet } from "../../../shell/dialogs/Sheet";

// The storyboard of the AI: its first page small, and all of it when it is pressed.
export function SketchCard({ pages }: { pages: readonly string[] }) {
  const [open, setOpen] = useState(false);
  if (!pages.length) return null;
  return (
    <>
      <button type="button" className="e-sketch" title="See the sketch in full" onClick={() => setOpen(true)}>
        <img src={pages[0]} alt="The sketch of the film" />
        <span>
          The sketch
          <IconArrowsMaximize size={14} stroke={2} />
        </span>
      </button>
      <Sheet open={open} title="The sketch" size="wide" onClose={() => setOpen(false)}>
        <div className="e-sketch-pages e-scroll">
          {pages.map((page, k) => (
            <img key={k} src={page} alt={`Page ${k + 1} of the sketch`} />
          ))}
        </div>
      </Sheet>
    </>
  );
}
