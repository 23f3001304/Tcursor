import type { KeyboardEvent } from "react";
import type { TextAnchor } from "../../../../shared/edit";
import { segmentedNextIndex } from "../../../controls/fields/Segmented";
import { ANCHOR_GRID } from "../textModel";

const nameOf = (a: TextAnchor) => {
  const [row, col] = a.split("_");
  if (row === "mid" && col === "center") return "Middle";
  return `${{ top: "Top", mid: "Middle", bottom: "Bottom" }[row]} ${col}`;
};

export function SpotGrid({ value, onChange }: { value: TextAnchor; onChange: (v: TextAnchor) => void }) {
  const onKeyDown = (e: KeyboardEvent<HTMLDivElement>) => {
    const at = ANCHOR_GRID.indexOf(value);
    const down = e.key === "ArrowDown" ? 3 : e.key === "ArrowUp" ? -3 : 0;
    const next = down
      ? (at + down + ANCHOR_GRID.length) % ANCHOR_GRID.length
      : segmentedNextIndex(e.key, at, ANCHOR_GRID.length);
    if (next === null) return;
    e.preventDefault();
    onChange(ANCHOR_GRID[next]);
    e.currentTarget.querySelectorAll<HTMLButtonElement>("button")[next]?.focus();
  };
  return (
    <div
      className="e-places"
      role="radiogroup"
      aria-label="Place in the picture"
      data-name="Place"
      onKeyDown={onKeyDown}
    >
      {ANCHOR_GRID.map((a) => (
        <button
          key={a}
          type="button"
          role="radio"
          aria-checked={a === value}
          aria-label={nameOf(a)}
          title={nameOf(a)}
          tabIndex={a === value ? 0 : -1}
          onClick={() => onChange(a)}
        />
      ))}
    </div>
  );
}
