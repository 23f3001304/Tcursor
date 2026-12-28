import { IconDots } from "@tabler/icons-react";
import { cellOf, withCell, type Table } from "../../../../shared/art/read/tables";
import type { Row } from "../../../../shared/art/types";
import type { Asset } from "../../../../shared/ipc/graphics";
import { Btn } from "../../../controls/Controls";
import { below, useMenu } from "../../../menu/MenuHost";
import { tidy } from "../../../menu/types";
import { Pick } from "../../free/parts/Choice";
import { Cell } from "../parts/Cell";
import { SignButton, SignPick } from "../parts/SignPick";

const BESIDE = 1;

export function RowFields({
  table,
  row,
  at,
  accent,
  signs,
  pictures,
  onSigns,
  onName,
  onRow,
  onMove,
  onRemove,
  onHold,
}: {
  table: Table;
  row: Row;
  at: number;
  accent: string;
  signs: boolean;
  pictures: readonly Asset[];
  onSigns: () => void;
  onName: (name: string) => void;
  onRow: (change: (r: Row) => Row) => void;
  onMove: (by: 1 | -1) => void;
  onRemove: () => void;
  onHold: (on: boolean) => void;
}) {
  const menu = useMenu();
  const { columns, rows, chart } = table;
  const nth = at + 1;
  const held = !!chart?.focus.includes(row.name ?? "");
  const value = (i: number, caption: string) => (
    <Cell
      key={i}
      label={caption ? `Row ${nth}, ${caption}` : `Row ${nth}, value`}
      number
      value={`${cellOf(row, i)}`}
      onChange={(v) => onRow((r) => withCell(r, i, Number(v)))}
    />
  );
  const more = (el: Element) =>
    menu.open(below(el), {
      title: row.name || `Row ${nth}`,
      hint: "",
      items: tidy([
        chart && { label: "Stands out", on: held, run: () => onHold(!held) },
        chart && "-",
        { label: "Move up", off: at === 0, run: () => onMove(-1) },
        { label: "Move down", off: at === rows.length - 1, run: () => onMove(1) },
        { label: "Remove", bad: true, off: rows.length < 2, run: onRemove },
      ]),
    });
  return (
    <div className="e-trow">
      <div>
        {table.icons && (
          <SignButton label={`Icon of row ${nth}`} name={row.icon ?? ""} open={signs} onOpen={onSigns} />
        )}
        <span className="e-tname">
          <Cell label={`Row ${nth}, name`} value={row.name ?? ""} max={160} onChange={onName} />
          {held && <i style={{ background: accent }} role="img" aria-label="Stands out" title="Stands out" />}
        </span>
        {columns.length === BESIDE && value(0, columns[0])}
        <Btn
          label={`More for row ${nth}`}
          icon={<IconDots size={16} />}
          onClick={(e) => more(e.currentTarget)}
        />
      </div>
      {signs && <SignPick value={row.icon ?? ""} onPick={(icon) => onRow((r) => ({ ...r, icon }))} />}
      {table.pictures && (
        <Pick
          label="Shows"
          value={row.asset ?? ""}
          options={[
            ...(pictures.some((a) => a.id === row.asset)
              ? []
              : [{ value: row.asset ?? "", label: "No picture" }]),
            ...pictures.map((a) => ({ value: a.id, label: a.name })),
          ]}
          onChange={(asset) => onRow((r) => ({ ...r, asset }))}
        />
      )}
      {columns.length > BESIDE && (
        <div className="e-tvalues">
          {columns.map((c, i) => (
            <label key={i}>
              {c && <span>{c}</span>}
              {value(i, c)}
            </label>
          ))}
        </div>
      )}
      {table.notes && (
        <Cell
          label={`Row ${nth}, note`}
          placeholder="Note"
          value={row.note ?? ""}
          max={160}
          onChange={(note) => onRow((r) => ({ ...r, note }))}
        />
      )}
    </div>
  );
}
