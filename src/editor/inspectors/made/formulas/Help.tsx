import { isSheets } from "../../../../shared/made/made";
import { LOOKING, MADE_FUNCTIONS, PIXEL_NAMES, SHEET_NAMES, WORD_NAMES } from "../../../../shared/made/names";
import type { Part } from "../../../../shared/made/types";
import { Disclosure } from "../../../controls/Controls";

const Functions = ({ name, all }: { name: string; all: readonly string[] }) => (
  <section className="e-known">
    <h4>{name}</h4>
    <div className="e-functions" role="group" aria-label={name}>
      {all.map((f) => (
        <span key={f}>{f}</span>
      ))}
    </div>
  </section>
);

export function Help({ part, word }: { part: Part; word: boolean }) {
  const names = isSheets(part) ? SHEET_NAMES : PIXEL_NAMES;
  return (
    <Disclosure id="made-help" label="Names and functions">
      <p>
        A length of 1 is the height of the picture, 0 is its middle, and down is more. Times are in seconds.
      </p>
      {(word ? [...names, WORD_NAMES] : names).map((g) => (
        <section key={g.name} className="e-known">
          <h4>{g.name}</h4>
          <dl className="e-names">
            {g.names.map(([name, is]) => (
              <div key={name}>
                <dt>{name}</dt>
                <dd>{is}</dd>
              </div>
            ))}
          </dl>
        </section>
      ))}
      <Functions name="Functions" all={MADE_FUNCTIONS} />
      <Functions name="What the picture shows elsewhere" all={LOOKING} />
    </Disclosure>
  );
}
