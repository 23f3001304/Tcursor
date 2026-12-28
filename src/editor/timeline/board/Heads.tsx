import type { RefCallback } from "react";
import { IconEyeOff, IconVolumeOff } from "@tabler/icons-react";
import { useMenu } from "../../menu/MenuHost";
import { Glyph, type Mark } from "../../shell/glyphs/Glyph";
import type { ShellProps } from "../../shell/shellProps";
import type { Engine } from "../engine/Engine";
import { headMenu } from "../menus/headMenu";
import { setShown } from "../menus/trackState";
import type { TrackId } from "../model/blocks";
import { TRACK_NAMES } from "../model/tracks";

const MARKS: Record<TrackId, Mark> = {
  film: "recording",
  mic: "sound",
  system: "sound",
  sound: "sound",
  voice: "voice",
  music: "music",
  zoom: "zoom",
  caption: "captions",
  layout: "layout",
  camera: "camera",
  effect: "effects",
};

export function Heads({
  p,
  line,
  tracks,
  off,
  inner,
}: {
  p: ShellProps;
  line: Engine | null;
  tracks: readonly TrackId[];
  off: ReadonlySet<TrackId>;
  inner: RefCallback<HTMLDivElement>;
}) {
  const menu = useMenu();
  return (
    <div className="e-heads">
      <div ref={inner}>
        {tracks.map((id) => {
          const name = TRACK_NAMES[id];
          const hidden = off.has(id);
          const Off = id === "caption" ? IconEyeOff : IconVolumeOff;
          return (
            <div
              key={id}
              data-track={id}
              className={`e-head${hidden ? " off" : ""}`}
              onContextMenu={(e) => {
                e.preventDefault();
                menu.open({ x: e.clientX, y: e.clientY }, headMenu(p, id, off));
              }}
            >
              <button
                type="button"
                className="name"
                aria-label={`${name} track`}
                onClick={() => line?.workIn(id)}
              >
                <Glyph of={MARKS[id]} size={16} />
                <span>{name}</span>
              </button>
              {hidden && (
                <button
                  type="button"
                  className="eye"
                  aria-label={id === "caption" ? "Show captions" : `Unmute ${name.toLowerCase()}`}
                  title={id === "caption" ? "Hidden. Click to show" : "Muted. Click to unmute"}
                  onClick={() => setShown(p, id, true)}
                >
                  <Off size={16} stroke={1.8} />
                </button>
              )}
            </div>
          );
        })}
      </div>
    </div>
  );
}
