import type { Part, PartChange } from "../../../../shared/art/types";
import type { Placed } from "../../../../shared/art/read/parts";
import { fillTone } from "../../../../shared/art/read/tones";
import { fromTable, MAX_TEXT, readText, writeText } from "../../../../shared/art/read/words";
import { assetsNow } from "../../../hooks/assets/assets";
import { pct } from "../../parts/item";
import { Share } from "../../free/parts/Share";
import { Pick } from "../../free/parts/Choice";
import { Words } from "../../text/fields/Words";
import { ToneField } from "../look/ToneField";
import type { GraphicProps } from "../parts/props";
import { SignPick } from "../parts/SignPick";
import { ByHand } from "./ByHand";

const LINES = ["line", "link"];
const COLOURED = ["box", "oval", "path", "words", "icon"];
const LETTERS = 64;
const HALF_TURN = 180;
const OF_ROW = "row";

const turned = (v: number) => `${v}°`;
const lineOnly = (p: Part) => LINES.includes(p.kind) || (p.kind === "path" && !p.fill && !!p.line);

export function PartFields({ art, send, placed }: GraphicProps & { placed: Placed }) {
  const { part, of } = placed;
  const id = part.id!;
  const put = (change: PartChange) => send({ parts: { [id]: change } });
  const n = of === null ? 1 : (art.data?.[of]?.length ?? part.many?.n ?? 1);
  const [wide, high] = art.size;
  const table = part.text !== undefined && fromTable(part.text);
  const at = (label: string, key: "x" | "y", room: number) => (
    <ByHand
      label={label}
      value={part[key]}
      usual={0}
      n={n}
      min={-Math.round(room / 4)}
      max={Math.round(room * 1.1)}
      show={(v) => pct((v / room) * 100)}
      onChange={(v) => void put({ [key]: v })}
    />
  );
  const pictures = assetsNow().filter((a) => a.kind === "picture" || a.kind === "moving");
  const known = pictures.some((a) => a.id === part.asset);
  return (
    <>
      {of !== null && <p>There is one for each row of the table, and a change is on all of them.</p>}
      {part.kind === "words" && !table && (
        <Words
          name="Text of this part"
          value={readText(part.text ?? "").shown}
          max={MAX_TEXT}
          onChange={(shown) => put({ text: writeText({ ...readText(part.text ?? ""), shown }) })}
        />
      )}
      {table && <p>Its text comes from the table or from a formula.</p>}
      {part.kind === "icon" && part.icon !== OF_ROW && (
        <SignPick value={part.icon ?? ""} onPick={(icon) => void put({ icon })} />
      )}
      {part.kind === "picture" && pictures.length > 0 && (
        <Pick
          label="Shows"
          value={part.asset ?? ""}
          options={[
            ...(known ? [] : [{ value: part.asset ?? "", label: "What it came with" }]),
            ...pictures.map((a) => ({ value: a.id, label: a.name })),
          ]}
          onChange={(asset) => put({ asset })}
        />
      )}
      {COLOURED.includes(part.kind) && !lineOnly(part) && (
        <ToneField
          art={art}
          label="Colour"
          tone={fillTone(part.fill)}
          usual="ink"
          onChange={(fill) => put({ fill })}
        />
      )}
      {lineOnly(part) && (
        <ToneField
          art={art}
          label="Colour"
          tone={part.line ?? null}
          usual="ink"
          onChange={(line) => put({ line })}
        />
      )}
      {part.kind === "words" ? (
        <ByHand
          label="Letter size"
          value={part.size}
          usual={LETTERS}
          n={n}
          min={12}
          max={400}
          show={(v) => `${Math.round(v)}`}
          onChange={(size) => void put({ size })}
        />
      ) : (
        <ByHand
          label="Size"
          value={part.scale}
          usual={1}
          n={n}
          min={0.1}
          max={3}
          step={0.01}
          show={(v) => pct(v * 100)}
          onChange={(scale) => void put({ scale })}
        />
      )}
      {at("Left and right", "x", wide)}
      {at("Up and down", "y", high)}
      <ByHand
        label="Turn"
        value={part.turn}
        usual={0}
        n={n}
        min={-HALF_TURN}
        max={HALF_TURN}
        show={turned}
        onChange={(turn) => void put({ turn })}
      />
      <ByHand
        label="Opacity"
        value={part.alpha}
        usual={1}
        n={n}
        min={0}
        max={1}
        step={0.01}
        show={(v) => pct(v * 100)}
        onChange={(alpha) => void put({ alpha })}
      />
      <Share label="Shadow" value={part.shade ?? 0} usual={0} onChange={(shade) => put({ shade })} />
    </>
  );
}
