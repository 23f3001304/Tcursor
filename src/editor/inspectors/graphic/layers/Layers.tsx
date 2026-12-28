import { useState } from "react";
import { KIND_NAME, partName, plainName, placedParts, type Placed } from "../../../../shared/art/read/parts";
import { fromTable, readText } from "../../../../shared/art/read/words";
import type { Asset } from "../../../../shared/ipc/graphics";
import { Disclosure } from "../../../controls/Controls";
import { useAssets } from "../../../hooks/assets/assets";
import { ASSET_KIND } from "../../../timeline/model/graphicThings";
import { Card } from "../../free/motion/card/Card";
import type { GraphicProps } from "../parts/props";
import { PartFields } from "./PartFields";

function saysOf({ part }: Placed, assets: readonly Asset[]): string {
  const inside = part.parts?.length ?? 0;
  const holds = `${inside} part${inside === 1 ? "" : "s"} inside`;
  if (part.kind === "group") return holds;
  if (part.kind === "stage") return `${KIND_NAME.stage}, ${holds}`;
  if (part.art) return part.art.say || KIND_NAME.graphic;
  if (part.chart) return plainName(part.chart.kind);
  const shown = assets.find((a) => a.id === part.asset);
  if (shown) return `${ASSET_KIND[shown.kind]}, ${shown.name}`;
  if (part.icon) return part.icon === "row" ? "From the table" : plainName(part.icon);
  if (part.kind !== "words" || part.text === undefined) return KIND_NAME[part.kind];
  return fromTable(part.text) ? "From the table or a formula" : readText(part.text).shown;
}

// The part at the bottom comes last, as in every list of layers. What lies in a group stands under it.
function fromTop(parts: readonly Placed[]): Placed[] {
  const runs: Placed[][] = [];
  const least = Math.min(...parts.map((p) => p.depth));
  for (const p of parts) {
    if (p.depth === least) runs.push([p]);
    else runs[runs.length - 1].push(p);
  }
  return runs.reverse().flatMap(([head, ...rest]) => [head, ...(rest.length ? fromTop(rest) : [])]);
}

export function Layers(p: GraphicProps) {
  const [open, setOpen] = useState<string | null>(null);
  const assets = useAssets();
  const all = placedParts(p.art.parts).filter(({ part }) => part.id);
  if (!all.length) return null;
  return (
    <Disclosure id="graphic-layers" label="Layers" note={`${all.length}`}>
      {fromTop(all).map((placed) => {
        const id = placed.part.id!;
        return (
          <div key={id} className="e-layer" style={{ paddingLeft: Math.min(placed.depth, 3) * 12 }}>
            <Card
              name={partName(placed.part)}
              says={saysOf(placed, assets)}
              open={open === id}
              onOpen={() => setOpen(open === id ? null : id)}
              onDrop={all.length > 1 ? () => void p.send({ parts: { [id]: null } }) : undefined}
            >
              {open === id && <PartFields {...p} placed={placed} />}
            </Card>
          </div>
        );
      })}
    </Disclosure>
  );
}
