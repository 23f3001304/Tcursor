import { looksBack, MOST_PAST, usesName } from "../../../../shared/made/made";
import type { Made, MadeChange } from "../../../../shared/made/types";
import { Slider } from "../../../controls/Controls";
import { Choice, Pick } from "../../free/parts/Choice";
import { EASES } from "../../free/model/options";
import { Seconds } from "../../parts/Seconds";

const FRAMES = [
  { value: "0", label: "Smooth", title: "As smooth as the video" },
  { value: "24", label: "24", title: "24 pictures a second, as in films" },
  { value: "12", label: "12", title: "12 pictures a second, as in drawn animation" },
  { value: "8", label: "8", title: "8 pictures a second" },
];

// Only what this effect listens to: one that does not say how far it is in comes and goes by itself.
export const comes = (m: Made): boolean => usesName(m, "p");
export const steps = (m: Made): boolean => !!m.fps || usesName(m, "p", "t", "left", "frame");

export function Movement({ made, send }: { made: Made; send: (change: MadeChange) => Promise<unknown> }) {
  const fps = String(made.fps ?? 0);
  const own = FRAMES.some((f) => f.value === fps) ? [] : [{ value: fps, label: fps }];
  return (
    <>
      {comes(made) && (
        <>
          <Seconds
            label="Comes in"
            none="At once"
            ms={made.come * 1000}
            onChange={(ms) => void send({ come: ms / 1000 })}
          />
          <Seconds
            label="Goes out"
            none="At once"
            ms={made.go * 1000}
            onChange={(ms) => void send({ go: ms / 1000 })}
          />
          <Pick label="Movement" value={made.ease} options={EASES} onChange={(ease) => send({ ease })} />
        </>
      )}
      {looksBack(made) && (
        <Slider
          label="Looks back"
          min={0}
          max={MOST_PAST}
          step={0.1}
          value={made.past ?? 0}
          usual={0}
          formatValue={(s) => (s ? `${s} s` : "Not at all")}
          onChange={(past) => void send({ past })}
        />
      )}
      {steps(made) && (
        <Choice
          label="Frames"
          value={fps}
          options={[...FRAMES, ...own]}
          onChange={(v) => send({ fps: Number(v) })}
        />
      )}
    </>
  );
}
