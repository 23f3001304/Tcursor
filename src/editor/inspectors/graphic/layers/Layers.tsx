import { useState } from "react";
import { KIND_NAME, partName, plainName, placedParts, type Placed } from "../../../../shared/art/read/parts";
import { fromTable, readText } from "../../../../shared/art/read/words";
import { Disclosure } from "../../../controls/Controls";
import { Card } from "../../free/motion/card/Card";
import type { GraphicProps } from "../parts/props";
import { PartFields } from "./PartFields";

function saysOf({ part }: Placed): string {
  const inside = part.parts?.length ?? 0;
  if (part.kind === "group") return `${inside} part${inside === 1 ? "" : "s"} inside`;
  if (part.chart) return plainName(part.chart.kind);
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
              says={saysOf(placed)}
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
