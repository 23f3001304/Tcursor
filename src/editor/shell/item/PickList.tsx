import { markFor, spanFor, wordFor, type SelectedClip } from "../../model/selected";
import { clock } from "../../util/clock";
import { Glyph } from "../glyphs/Glyph";

const idOf = (h: SelectedClip): string => {
  const thing = Object.values(h).find((v): v is { id: string } => typeof v === "object");
  return thing!.id;
};

export function PickList({ hits, onPick }: { hits: readonly SelectedClip[]; onPick: (id: string) => void }) {
  return (
    <div className="e-picks" role="group" aria-label="Picked things">
      {hits.map((h) => {
        const span = spanFor(h);
        return (
          <button key={idOf(h)} type="button" onClick={() => onPick(idOf(h))}>
            <Glyph of={markFor(h)} size={16} />
            <span>{wordFor(h)}</span>
            {span && <small>{clock(span[0], 0)}</small>}
          </button>
        );
      })}
    </div>
  );
}
