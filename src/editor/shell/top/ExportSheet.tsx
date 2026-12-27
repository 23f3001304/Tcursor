import { useEffect, useState } from "react";
import { IconFolderOpen } from "@tabler/icons-react";
import { revealItemInDir } from "@tauri-apps/plugin-opener";
import type { ExportSettings } from "../../../shared/ipc";
import { Btn, Disclosure, Segmented, Slider } from "../../controls/Controls";
import { SunriseMark } from "../../../shared/brand/SunriseMark";
import { clock } from "../../util/clock";
import { estimateEtaMs } from "../dialogs/exportEta";
import { crfOf, FORMATS, qualityOf, RATES, SIZES } from "./exportChoice";

export function ExportOptions({
  value,
  onChange,
  onStart,
}: {
  value: ExportSettings;
  onChange: (v: ExportSettings) => void;
  onStart: () => void;
}) {
  const set = (part: Partial<ExportSettings>) => onChange({ ...value, ...part });
  const gif = value.format === "gif";
  return (
    <>
      <h2>Export</h2>
      <Segmented
        ariaLabel="Format"
        options={[...FORMATS]}
        value={value.format}
        onChange={(format) => set({ format })}
      />
      <Segmented
        ariaLabel="Size"
        options={[...SIZES]}
        value={value.resolution}
        onChange={(resolution) => set({ resolution })}
      />
      <Disclosure id="export">
        <Segmented
          ariaLabel="Frame rate"
          options={[...RATES]}
          value={value.fps}
          onChange={(fps) => set({ fps })}
        />
        {!gif && (
          <Slider
            label="Quality"
            min={0}
            max={100}
            step={10}
            value={qualityOf(value.quality_crf)}
            formatValue={(v) => `${v}%`}
            onChange={(v) => set({ quality_crf: crfOf(v) })}
          />
        )}
      </Disclosure>
      <Btn kind="solid" onClick={onStart}>
        Export {FORMATS.find((f) => f.value === value.format)!.label}
      </Btn>
    </>
  );
}

export function ExportRunning({
  pct,
  startedAt,
  onCancel,
}: {
  pct: number;
  startedAt: number | null;
  onCancel: () => void;
}) {
  const [now, setNow] = useState(() => Date.now());
  useEffect(() => {
    const t = setInterval(() => setNow(Date.now()), 1000);
    return () => clearInterval(t);
  }, []);
  const left = startedAt === null ? null : estimateEtaMs(now - startedAt, pct);
  return (
    <>
      <div className="e-exp-sun">
        <SunriseMark size={96} scene="progress" done={pct / 100} />
      </div>
      <h2>Exporting, {pct}%</h2>
      <p>
        {left === null ? "Working out how long this takes." : `About ${clock(left, 0)} left.`} You can keep
        editing.
      </p>
      <Btn kind="soft" onClick={onCancel}>
        Cancel export
      </Btn>
    </>
  );
}

export function ExportDone({ path, onAgain }: { path: string; onAgain: () => void }) {
  return (
    <>
      <div className="e-exp-sun">
        <SunriseMark size={96} hops />
      </div>
      <h2>Your video is ready</h2>
      {path && <p>{path.split(/[\\/]/).pop()}</p>}
      <div className="e-exp-row">
        <Btn onClick={onAgain}>Export again</Btn>
        {path && (
          <Btn
            kind="solid"
            icon={<IconFolderOpen size={16} />}
            onClick={() => void revealItemInDir(path).catch(() => {})}
          >
            Show file
          </Btn>
        )}
      </div>
    </>
  );
}

export function ExportFailed({ error, onAgain }: { error: string; onAgain: () => void }) {
  return (
    <>
      <h2>The export stopped</h2>
      <p>{error}</p>
      <Btn kind="solid" onClick={onAgain}>
        Try again
      </Btn>
    </>
  );
}
