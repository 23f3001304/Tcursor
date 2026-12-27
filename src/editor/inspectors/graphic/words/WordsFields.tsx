import type { Part } from "../../../../shared/art/types";
import { partName } from "../../../../shared/art/read/parts";
import { hasNumber, MAX_TEXT, ownWords, readText, writeText } from "../../../../shared/art/read/words";
import { Disclosure, SwitchRow } from "../../../controls/Controls";
import { Words } from "../../text/fields/Words";
import type { GraphicProps } from "../parts/props";

const MOST = 5;
const ZERO = "0";
const SIGNS = /^-?[\d.,\s%x×k+]*$/i;

function Field({ part, send, name }: Pick<GraphicProps, "send"> & { part: Part; name: string }) {
  const said = readText(part.text ?? "");
  const write = (next: typeof said) => send({ parts: { [part.id!]: { text: writeText(next) } } });
  const counts = said.from !== null || (hasNumber(said.shown) && SIGNS.test(said.shown));
  return (
    <>
      <label className="e-worded">
        {name}
        <Words
          name={name}
          value={said.shown}
          max={MAX_TEXT}
          onChange={(shown) => write({ ...said, shown })}
        />
      </label>
      {counts && (
        <SwitchRow
          label="Counts up to it"
          on={said.from !== null}
          onChange={(on) => void write({ shown: said.shown, from: on ? ZERO : null })}
        />
      )}
    </>
  );
}

// Every text that is written in the drawing itself. Texts of a table are changed in the table.
export function WordsFields({ art, send }: GraphicProps) {
  const all = ownWords(art);
  const field = (p: Part) => <Field key={p.id} part={p} name={partName(p)} send={send} />;
  return (
    <>
      {all.slice(0, MOST).map(field)}
      {all.length > MOST && (
        <Disclosure id="graphic-words" label="More words" note={`${all.length - MOST}`}>
          {all.slice(MOST).map(field)}
        </Disclosure>
      )}
    </>
  );
}
