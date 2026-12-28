import { partName } from "../../../../shared/art/read/parts";
import type { ArtChange, Part } from "../../../../shared/art/types";
import { Item, Picker } from "../../../controls/Controls";
import type { GraphicProps } from "../parts/props";
import { SWAPS } from "../parts/swaps";
import { TableFields } from "../words/TableFields";
import { WordsFields } from "../words/WordsFields";

// A graphic that lies in this one: what it is, its words and its tables.
export function InnerFields({ part, send }: Pick<GraphicProps, "send"> & { part: Part }) {
  const art = part.art!;
  const own = { art, send: (change: ArtChange) => send({ parts: { [part.id!]: { art: change } } }) };
  return (
    <Item>
      <div className="e-table" role="group" aria-label={partName(part)}>
        <h3>{art.say || partName(part)}</h3>
        <WordsFields {...own} />
        <TableFields {...own} />
        <Picker
          value={art.like ?? ""}
          options={SWAPS}
          onChange={(like) => void own.send({ like })}
          ariaLabel={`Another graphic in the place of ${partName(part)}`}
          label="Swap for another"
        />
      </div>
    </Item>
  );
}
