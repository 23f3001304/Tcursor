import { memo } from "react";
import "./sound.css";

const [STEP, BAR, HIGH] = [3, 1.8, 20];

const pathOf = (wave: string): string =>
  [...wave]
    .map((c, i) => {
      const h = Math.max(1.2, (Number(c) / 9) * HIGH);
      return `M${i * STEP} ${((HIGH - h) / 2).toFixed(2)}h${BAR}v${h.toFixed(2)}h-${BAR}Z`;
    })
    .join("");

// The wave of a sound on its card. While it is heard, `secs` long, the light runs along it.
export const WaveArt = memo(function WaveArt({ wave, secs }: { wave: string; secs?: number }) {
  const path = pathOf(wave);
  const box = { viewBox: `0 0 ${wave.length * STEP - STEP + BAR} ${HIGH}`, preserveAspectRatio: "none" };
  return (
    <span className="e-lookart e-wave" aria-hidden>
      <svg {...box}>
        <path d={path} />
      </svg>
      {secs !== undefined && (
        <svg {...box} className="lit" style={{ animationDuration: `${secs}s` }}>
          <path d={path} />
        </svg>
      )}
    </span>
  );
});
