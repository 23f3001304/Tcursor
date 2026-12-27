import { useState } from "react";
import { bodyOf, isSheets, withBody } from "../../../../shared/made/made";
import type { Pixels, Sheets } from "../../../../shared/made/types";
import { Picker } from "../../../controls/Controls";
import { Card } from "../../free/motion/card/Card";
import { formulaOf, isAt, nameOfPart, withFormula, withoutPart, withPart } from "./model/body";
import { keysOf, type Key } from "./model/keys";
import type { Draft } from "./model/useDraft";
import { FormulaField } from "./parts/FormulaField";
import { PixelSet, SheetSet, type PartPlace } from "./parts/PartSettings";

export function PartCard({
  at,
  place,
  draft,
  open,
  onOpen,
}: {
  at: number;
  place: PartPlace;
  draft: Draft;
  open: boolean;
  onOpen: () => void;
}) {
  const { body, wrong, edit } = draft;
  const part = body.parts[at];
  // An emptied formula is none any more, but its field stays while it is being written anew.
  const [held, setHeld] = useState<string | null>(null);
  const all = keysOf(part, place.on === "cut");
  const has = (k: Key) => !!formulaOf(part, k.key) || k.key === held || isAt(wrong, at, k.key);
  const used = all.filter(has);
  const free = all.filter((k) => !has(k));
  const many = body.parts.length > 1;
  const write = (k: Key, text: string | undefined, atOnce = false) =>
    edit(withFormula(body, at, k.key, text), { part: at, key: k.key }, atOnce);
  const put = (change: Pixels | Sheets) =>
    edit(withPart(body, at, withBody(part, change)), { part: at, key: "" }, true);
  return (
    <Card
      name={many ? `${at + 1}. ${nameOfPart(part)}` : nameOfPart(part)}
      says={used.map((k) => k.label).join(", ") || "Nothing yet"}
      open={open}
      onOpen={onOpen}
      onDrop={many ? () => edit(withoutPart(body, at), { part: 0, key: "" }, true) : undefined}
    >
      {isSheets(part) ? (
        <SheetSet v={part.sheets} place={place} put={put} />
      ) : (
        <PixelSet v={bodyOf(part) as Pixels} place={place} put={put} />
      )}
      {used.map((k) => (
        <FormulaField
          key={k.key}
          of={k}
          value={formulaOf(part, k.key) ?? ""}
          why={isAt(wrong, at, k.key) ? wrong!.why : ""}
          onEdit={(text) => {
            setHeld(k.key);
            write(k, text);
          }}
          onDrop={() => {
            setHeld(null);
            write(k, undefined, true);
          }}
        />
      ))}
      {free.length > 0 && (
        <Picker
          value=""
          ariaLabel="Add a formula"
          label="Add a formula"
          options={free.map((k) => ({ value: k.key as string, label: k.label, title: k.says }))}
          onChange={(key) => {
            const k = free.find((f) => f.key === key)!;
            write(k, k.first, true);
          }}
        />
      )}
    </Card>
  );
}
