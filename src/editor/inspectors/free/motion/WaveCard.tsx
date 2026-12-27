import type { Wave } from "../../../../shared/words/types";
import { Segmented, Slider } from "../../../controls/Controls";
import { MOST_OF, sayUnit, STEP_OF, UNIT_OF } from "../model/motion/pose";
import { dropWave, patchWave, sayWave, sayWaveTiming } from "../model/motion/steps";
import { AROUNDS, BYS, SHAPES, WHATS, whoOf, whoOptions } from "../model/options";
import { Pick } from "../parts/Choice";
import type { FreeProps } from "../parts/props";
import { Card } from "./card/Card";

const USUAL: Record<ReturnType<typeof unitOf>, number> = {
  letters: 0.12,
  turns: 8,
  share: 0.12,
  signed: 0.12,
  weight: 250,
  width: 30,
};
const unitOf = (what: Wave["what"]) => UNIT_OF[what];

export function WaveCard({
  w,
  send,
  at,
  open,
  onOpen,
}: FreeProps & { at: number; open: boolean; onOpen: () => void }) {
  const wave = w.waves[at];
  const patch = (change: Partial<Wave>) => send(patchWave(w, at, change));
  const unit = unitOf(wave.what);
  const most = Math.max(MOST_OF[unit], Math.abs(wave.much));
  const who = whoOptions(wave.who);
  return (
    <Card
      name={sayWave(wave)}
      says={sayWaveTiming(wave)}
      span={[0, 1]}
      open={open}
      onOpen={onOpen}
      onDrop={() => void send(dropWave(w, at))}
    >
      <Pick
        label="Moves"
        value={wave.what}
        options={WHATS}
        onChange={(what) => patch(unitOf(what) === unit ? { what } : { what, much: USUAL[unitOf(what)] })}
      />
      <Pick label="How" value={wave.shape} options={SHAPES} onChange={(shape) => patch({ shape })} />
      <Slider
        min={-most}
        max={most}
        step={STEP_OF[unit]}
        value={wave.much}
        onChange={(much) => void patch({ much })}
        label="How far"
        formatValue={(v) => sayUnit(unit, v)}
      />
      <Slider
        min={0.1}
        max={Math.max(8, wave.secs)}
        step={0.05}
        value={wave.secs}
        onChange={(secs) => void patch({ secs })}
        label="Once every"
        formatValue={(v) => `${v.toFixed(2)} s`}
      />
      <Segmented value={wave.by} options={BYS} onChange={(by) => void patch({ by })} ariaLabel="Moves by" />
      <Slider
        min={-0.5}
        max={0.5}
        step={0.01}
        value={wave.lag}
        onChange={(lag) => void patch({ lag })}
        label="Delay"
        formatValue={(v) => `${Math.round(v * 100)}%`}
      />
      <Pick
        label="For"
        value={who.value}
        options={who.options}
        onChange={(v) => patch({ who: whoOf(v, wave.who) })}
      />
      <Pick label="Around" value={wave.around} options={AROUNDS} onChange={(around) => patch({ around })} />
    </Card>
  );
}
