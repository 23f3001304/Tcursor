import { useEffect, useMemo, useRef, useState, useSyncExternalStore } from "react";
import { assetStill, graphicOf, graphicStill } from "../../../../shared/art/ready";
import { mixOf } from "../../../../shared/looks/catalog";
import { textStill } from "../../../../shared/words/recipes";
import { Glyph, type Mark } from "../../../shell/glyphs/Glyph";
import type { ShellProps } from "../../../shell/shellProps";
import { Art } from "../../../timeline/add/Art";
import type { Thing } from "../../../timeline/model/things";
import { WaveArt } from "../../sound/WaveArt";
import { TimeArt } from "../EffectArt";
import { inSight } from "./inSight";
import { stillsFor, type Stills } from "./stills";

const MOST_STRIPS = 3;
const EARLY = 0.3;

export function useStills({
  folder,
  timeMsRef,
  dur,
}: Pick<ShellProps, "folder" | "timeMsRef" | "dur">): Stills {
  const pics = stillsFor(folder, timeMsRef.current || dur * EARLY);
  useEffect(() => pics.again(), [pics]);
  return pics;
}

function looksIn(t: Thing): string[] {
  if (t.id === "mix") return (mixOf(t.look!)?.parts ?? []).slice(0, MOST_STRIPS).map((q) => q.look);
  if (t.art?.like)
    return [graphicOf(t.art.like) ? graphicStill(t.art.like, t.art.style) : assetStill(t.art.like)];
  return [t.made?.still ?? (t.like ? textStill("text", t.like) : t.look!)];
}

export function StillArt({ looks: keys, mark, pics }: { looks: string; mark: Mark; pics: Stills }) {
  const at = useRef<HTMLSpanElement>(null);
  const looks = useMemo(() => keys.split(" "), [keys]);
  const ready = useSyncExternalStore(pics.subscribe, () => looks.filter((k) => pics.get(k)).length);
  // In another style the old picture stays until the new one is there.
  const [shown, setShown] = useState<readonly string[]>([]);
  if (ready === looks.length && shown !== looks) setShown(looks);
  useEffect(() => {
    let was = false;
    const show = (seen: boolean) => {
      if (seen !== was) looks.forEach(seen ? pics.want : pics.drop);
      was = seen;
    };
    const stop = inSight(at.current!, show);
    return () => {
      stop();
      show(false);
    };
  }, [looks, pics]);
  return (
    <span ref={at} className="e-lookart" aria-hidden>
      <Glyph of={mark} size={22} />
      {shown.map((k) => (
        <i key={k} style={{ backgroundImage: pics.get(k) }} />
      ))}
    </span>
  );
}

export function ThingArt({ of, pics }: { of: Thing; pics: Stills }) {
  if (of.sound) return <WaveArt wave={of.sound.wave} />;
  if (of.pic)
    return (
      <span className="e-lookart own" aria-hidden>
        <i style={{ backgroundImage: `url("${of.pic}")` }} />
      </span>
    );
  if (of.made && !of.made.still)
    return (
      <span className="e-lookart" aria-hidden>
        <Glyph of={of.mark} size={22} />
      </span>
    );
  if (of.look && of.id !== "text")
    return <StillArt looks={looksIn(of).join(" ")} mark={of.mark} pics={pics} />;
  return of.id === "speed" || of.id === "cut" ? <TimeArt of={of.id} /> : <Art of={of.id} />;
}
