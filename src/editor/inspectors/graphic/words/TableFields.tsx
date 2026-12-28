import { useEffect, useRef, useState } from "react";
import { IconPlus } from "@tabler/icons-react";
import {
  MAX_ROWS,
  moved,
  newRow,
  renamed,
  tableChange,
  tablesOf,
  type Table,
} from "../../../../shared/art/read/tables";
import { hexOf } from "../../../../shared/art/read/tones";
import type { ArtChange, Row } from "../../../../shared/art/types";
import { Btn } from "../../../controls/Controls";
import { useAssets } from "../../../hooks/assets/assets";
import { usePhotos } from "../../../hooks/assets/photos";
import { Cell } from "../parts/Cell";
import type { GraphicProps } from "../parts/props";
import { RowFields } from "./RowFields";

const MAX_COLUMNS = 60;

const columnsIn = (text: string): string[] =>
  text
    .split(",")
    .map((c) => c.trim())
    .filter(Boolean)
    .slice(0, MAX_COLUMNS);

function OneTable({ table, art, send }: GraphicProps & { table: Table }) {
  const [signsAt, setSignsAt] = useState<number | null>(null);
  // Two quick changes must not undo each other, so the next one starts from the last that was sent.
  const rows = useRef(table.rows);
  const [own, photos] = [useAssets(), usePhotos()];
  const pictures = [...own, ...photos].filter((a) => a.kind === "picture" || a.kind === "moving");
  useEffect(() => void (rows.current = table.rows), [table.rows]);
  const put = (next: Row[], change: ArtChange = tableChange(table, next)) => {
    rows.current = next;
    return send(change);
  };
  const edit = (at: number, change: (r: Row) => Row) =>
    put(rows.current.map((r, i) => (i === at ? change(r) : r)));
  const { chart, columns } = table;
  return (
    <div className="e-table" role="group" aria-label={table.name}>
      <h3>{table.name}</h3>
      {chart?.named && (
        <label className="e-worded">
          Columns, with a comma between them
          <Cell
            label="Columns"
            value={columns.join(", ")}
            onChange={(text) => {
              const next = columnsIn(text);
              if (next.length) void send(tableChange(table, null, { columns: next }));
            }}
          />
        </label>
      )}
      {table.rows.map((row, i) => (
        <RowFields
          key={i}
          table={table}
          row={row}
          at={i}
          accent={hexOf(art, "accent") ?? "currentColor"}
          signs={signsAt === i}
          pictures={pictures}
          onSigns={() => setSignsAt(signsAt === i ? null : i)}
          onName={(name) => {
            const next = rows.current.map((r, k) => (k === i ? { ...r, name } : r));
            void put(next, renamed({ ...table, rows: rows.current }, rows.current, i, name));
          }}
          onRow={(change) => void edit(i, change)}
          onMove={(by) => void put(moved(rows.current, i, i + by))}
          onRemove={() => void put(rows.current.filter((_, k) => k !== i))}
          onHold={(on) => {
            const name = row.name ?? "";
            const rest = (chart?.focus ?? []).filter((f) => f !== name);
            void send(tableChange(table, null, { focus: on ? [...rest, name] : rest }));
          }}
        />
      ))}
      <Btn
        kind="soft"
        disabled={table.rows.length >= MAX_ROWS}
        icon={<IconPlus size={15} stroke={2} />}
        onClick={() => void put([...rows.current, newRow(table)])}
      >
        Add a row
      </Btn>
      {chart && (
        <label className="e-worded">
          What stands after each number
          <Cell
            label="After each number"
            placeholder="Nothing"
            value={chart.after}
            max={12}
            onChange={(after) => void send(tableChange(table, null, { after }))}
          />
        </label>
      )}
    </div>
  );
}

export const TableFields = ({ art, send }: GraphicProps) => (
  <>
    {tablesOf(art).map((t) => (
      <OneTable key={t.key} table={t} art={art} send={send} />
    ))}
  </>
);
