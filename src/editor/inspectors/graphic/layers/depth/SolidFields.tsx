import { actOf, hasDepth, STUFFS, usualDepth } from "../../../../../shared/art/read/solids";
import type { Stuff } from "../../../../../shared/art/depth";
import type { Part, PartChange } from "../../../../../shared/art/types";
import type { Asset } from "../../../../../shared/ipc/graphics";
import { Pick } from "../../../free/parts/Choice";
import { ByHand } from "../ByHand";

const DEEPEST = 400;
const HALF_TURN = 180;
const ITS_OWN = "";
const STILL = "";

export function SolidFields({
  part,
  n,
  model,
  asset,
  put,
}: {
  part: Part;
  n: number;
  // A 3D file, which brings its own depth, its own materials and maybe movements.
  model: boolean;
  // Missing when it is no longer on the shelf, because only the video knows it then.
  asset?: Asset;
  put: (change: PartChange) => unknown;
}) {
  const acts = asset?.moves ?? (part.act ? [part.act] : []);
  const dressed = model || part.kind === "picture";
  return (
    <>
      {model && acts.length > 0 && (
        <Pick
          label="Movement"
          value={actOf(part.act, acts)}
          options={[
            { value: STILL, label: "Stands still" },
            ...acts.map((m) => ({ value: m, label: m.replace(/[_|]+/g, " ") })),
          ]}
          onChange={(act) => put({ act: act || null })}
        />
      )}
      {part.kind !== "group" && part.kind !== "stage" && (
        <Pick<Stuff | typeof ITS_OWN>
          label="Material"
          value={part.stuff ?? (dressed ? ITS_OWN : "matte")}
          options={[...(dressed ? [{ value: ITS_OWN, label: "Its own" } as const] : []), ...STUFFS]}
          onChange={(stuff) => put({ stuff: stuff || null })}
        />
      )}
      {!model && hasDepth(part) && (
        <ByHand
          label="Depth"
          value={part.deep}
          usual={usualDepth(part, n, asset?.kind === "drawing")}
          n={n}
          min={0}
          max={DEEPEST}
          show={(v) => `${Math.round(v)}`}
          onChange={(deep) => put({ deep })}
        />
      )}
      <ByHand
        label="Turn around"
        value={part.flip}
        usual={0}
        n={n}
        min={-HALF_TURN}
        max={HALF_TURN}
        show={(v) => `${Math.round(v)}°`}
        onChange={(flip) => put({ flip })}
      />
    </>
  );
}
