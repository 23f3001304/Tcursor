import { MAX_WORD } from "../../../../shared/made/made";
import type { MadeChange, Word } from "../../../../shared/made/types";
import { Slider } from "../../../controls/Controls";
import { FONTS } from "../../free/model/options";
import { Pick } from "../../free/parts/Choice";
import { Words } from "../../text/fields/Words";

export function OwnWord({ word, send }: { word: Word; send: (change: MadeChange) => Promise<unknown> }) {
  return (
    <>
      <Words
        name="Word"
        rows={1}
        max={MAX_WORD}
        value={word.text}
        onChange={(text) => send({ word: { text } })}
      />
      <Pick
        label="Letters"
        value={word.font as (typeof FONTS)[number]["value"]}
        options={FONTS}
        onChange={(font) => send({ word: { font } })}
      />
      <Slider
        min={1}
        max={1000}
        step={1}
        value={word.weight}
        onChange={(weight) => void send({ word: { weight } })}
        label="Weight"
      />
    </>
  );
}
