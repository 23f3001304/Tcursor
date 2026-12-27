import type { AskRow } from "../rows";
import { WayLine } from "./WayLine";

export const RowsCard = ({
  rows,
  lit,
  onLit,
  onPick,
  onWay,
}: {
  rows: readonly AskRow[];
  lit: number;
  onLit: (at: number) => void;
  onPick: (row: AskRow) => void;
  onWay: () => void;
}) => (
  <>
    {rows.map((r, k) => (
      <button
        key={r.id}
        type="button"
        tabIndex={-1}
        className={`e-menu-row${k === lit ? " lit" : ""}`}
        onPointerEnter={() => onLit(k)}
        onPointerDown={(e) => e.preventDefault()}
        onClick={() => onPick(r)}
      >
        <span className="ic">{r.icon}</span>
        <span className="name">{r.label}</span>
        {r.more && <small>{r.more}</small>}
      </button>
    ))}
    <WayLine onOpen={onWay} />
  </>
);
