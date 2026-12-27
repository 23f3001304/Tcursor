import { Disclosure, Slider } from "../../../../controls/Controls";
import { surfaceNote } from "../../model/notes";
import { OVERS } from "../../model/options";
import { Choice } from "../../parts/Choice";
import { Share } from "../../parts/Share";
import type { FreeProps } from "../../parts/props";

const LARGEST = 4;
const FASTEST = 3;

export const SurfaceFold = ({ w, send }: FreeProps) => {
  const { ink } = w;
  const { stuff } = ink;
  return (
    <Disclosure id="free-surface" label="Surface" note={surfaceNote(w)}>
      <Share label="Shine" value={ink.shine} onChange={(shine) => send({ ink: { shine } })} />
      <Share label="Bevel" value={stuff.bevel} onChange={(bevel) => send({ ink: { stuff: { bevel } } })} />
      <Share label="Gloss" value={stuff.gloss} onChange={(gloss) => send({ ink: { stuff: { gloss } } })} />
      <Share label="Metal" value={stuff.metal} onChange={(metal) => send({ ink: { stuff: { metal } } })} />
      <Share
        label="Texture size"
        value={stuff.scale}
        min={1 / LARGEST}
        max={LARGEST}
        onChange={(scale) => send({ ink: { stuff: { scale } } })}
      />
      <Slider
        min={-FASTEST}
        max={FASTEST}
        step={0.05}
        value={stuff.speed}
        onChange={(speed) => void send({ ink: { stuff: { speed } } })}
        label="Texture speed"
        formatValue={(v) => `${+v.toFixed(2)}×`}
      />
      <Choice
        label="Across"
        value={stuff.over}
        options={OVERS}
        onChange={(over) => send({ ink: { stuff: { over } } })}
      />
    </Disclosure>
  );
};
