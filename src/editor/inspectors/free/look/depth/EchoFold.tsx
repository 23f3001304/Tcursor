import type { Echo } from "../../../../../shared/words/types";
import { MAX_ECHOES } from "../../../../../shared/words/words";
import { Disclosure, Slider, SwitchRow } from "../../../../controls/Controls";
import { sayUnit } from "../../model/motion/pose";
import { echoNote } from "../../model/notes";
import { Share } from "../../parts/Share";
import type { FreeProps } from "../../parts/props";

const FAR = 3;

export const EchoFold = ({ w, send }: FreeProps) => {
  const { echo } = w;
  const off = echo.many === 0;
  const put = (change: Partial<Echo>) => send({ echo: change });
  const away = (key: "x" | "y" | "z", label: string) => (
    <Slider
      min={-FAR}
      max={FAR}
      step={0.05}
      value={echo[key]}
      onChange={(v) => void put({ [key]: v })}
      disabled={off}
      label={label}
      formatValue={(v) => sayUnit("letters", v)}
    />
  );
  return (
    <Disclosure id="free-echo" label="Echo and trail" note={echoNote(w)}>
      <Share label="Trail" value={w.trail} onChange={(trail) => send({ trail })} />
      <Slider
        min={0}
        max={MAX_ECHOES}
        step={1}
        value={echo.many}
        onChange={(many) => void put({ many })}
        label="Copies"
        formatValue={(v) => (v ? String(v) : "None")}
      />
      {away("y", "Each one lower by")}
      {away("x", "Across by")}
      {away("z", "Nearer by")}
      <Slider
        min={0}
        max={1}
        step={0.01}
        value={echo.lag}
        onChange={(lag) => void put({ lag })}
        disabled={off}
        label="Later by"
        formatValue={(v) => `${v.toFixed(2)} s`}
      />
      <Share label="Weaker by" value={echo.fade} disabled={off} onChange={(fade) => put({ fade })} />
      <SwitchRow
        label="On both sides"
        on={echo.both}
        disabled={off}
        onChange={(both) => void put({ both })}
      />
      <SwitchRow
        label="Hollow copies"
        on={echo.hollow}
        disabled={off}
        onChange={(hollow) => void put({ hollow })}
      />
    </Disclosure>
  );
};
