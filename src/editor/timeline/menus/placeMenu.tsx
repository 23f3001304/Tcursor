import {
  IconEar,
  IconGauge,
  IconMagnet,
  IconMessageCircle,
  IconPlayerSkipBack,
  IconPlayerSkipForward,
  IconPlus,
  IconPointer,
  IconScissors,
  IconVolume,
  IconVolumeOff,
} from "@tabler/icons-react";
import { tidy, type MenuItem, type MenuPoint, type MenuSpec } from "../../menu/types";
import { Glyph } from "../../shell/glyphs/Glyph";
import type { ShellProps } from "../../shell/shellProps";
import { TRIM_IN, TRIM_OUT, type Span, type TrackId } from "../model/blocks";
import { lengthOf } from "../model/quiet";
import { thingOf } from "../model/things";
import { TRACK_NAMES } from "../model/tracks";
import { captionItems } from "./captionItems";
import { addEffect } from "./effects/addEffect";
import { addGraphic } from "./effects/addGraphic";
import { addSound } from "./effects/addSound";
import { changeOver } from "./effects/changeOver";
import { SPEEDS } from "./kindItems";
import { allOf, choices, icon, nearest, type Choice } from "./parts";
import { setShown, setVolume } from "./trackState";

const PIECE_MS = 4000;
const NEAR_QUIET_MS = 300;
const VOLUMES: Choice<number>[] = [
  ["Quiet", 0.5, "50%"],
  ["As recorded", 1, "100%"],
  ["Loud", 1.5, "150%"],
];
const secs = (ms: number) => `${(ms / 1000).toFixed(1)} s`;

function quietAll(p: ShellProps): MenuItem[] {
  const n = p.quiet.length;
  if (!n) return [];
  return [
    {
      label: n > 1 ? `Cut all ${n} quiet parts` : "Cut the quiet part",
      icon: icon(IconEar),
      more: secs(lengthOf(p.quiet)),
      run: () => void p.auto.cutQuiet(),
    },
  ];
}

function edgeItem(p: ShellProps, t: number, which: "start" | "end"): MenuItem | null {
  if (p.doc.clips.length) return null;
  const id = which === "start" ? TRIM_IN : TRIM_OUT;
  const run = () => {
    const from = p.edits.blocks().find((b) => b.id === id)!;
    const to = which === "start" ? { ...from, e: t } : { ...from, s: t };
    void p.edits.change([{ from, to }]);
  };
  const I = which === "start" ? IconPlayerSkipBack : IconPlayerSkipForward;
  return { label: `${which === "start" ? "Start" : "End"} the video here`, icon: icon(I), run };
}

function filmItems(p: ShellProps, t: number, add: MenuItem): MenuItem[] {
  const quiet = p.quiet.find((q) => t >= q.s - NEAR_QUIET_MS && t <= q.e + NEAR_QUIET_MS);
  const part: Span = quiet ?? { s: Math.round(t), e: Math.round(Math.min(p.dur, t + PIECE_MS)) };
  const [start_ms, end_ms] = [part.s, part.e];
  return tidy([
    add,
    addEffect(p, t),
    addGraphic(p, t),
    addSound(p, t),
    changeOver(p, t),
    p.edits.canSplit(t) && {
      label: "Split here",
      icon: icon(IconScissors),
      keys: "S",
      run: () => void p.edits.split(t),
    },
    "-",
    {
      label: quiet ? "Cut this quiet part" : "Cut out a piece here",
      icon: icon(IconScissors),
      more: secs(end_ms - start_ms),
      run: () => void p.edits.addRun({ op: "add_cut", start_ms, end_ms }),
    },
    {
      label: quiet ? "Speed up this quiet part" : "Change the speed here",
      icon: icon(IconGauge),
      sub: choices(
        SPEEDS,
        undefined,
        (factor) => void p.edits.addRun({ op: "set_speed", start_ms, end_ms, factor }),
      ),
    },
    ...quietAll(p),
    "-",
    edgeItem(p, t, "start"),
    edgeItem(p, t, "end"),
  ]);
}

export function placeMenu(p: ShellProps, track: TrackId | null, t: number, at: MenuPoint): MenuSpec {
  const id = track ?? "film";
  const { settings } = p.doc;
  const add: MenuItem = {
    label: "Add something here",
    icon: icon(IconPlus),
    keys: "A",
    run: () => p.lineUi.openAdd({ ...at, t }),
  };
  const snap: MenuItem = {
    label: "Snap to edges",
    icon: icon(IconMagnet),
    on: p.lineUi.snap,
    run: p.lineUi.toggleSnap,
  };
  const make = (items: MenuItem[], hint: string): MenuSpec => ({
    title: TRACK_NAMES[id],
    hint,
    ask: p.ask,
    items: tidy(items),
  });
  const put = (thing: "zoom" | "layout" | "camera", label: string): MenuItem => ({
    label,
    icon: <Glyph of={thingOf(thing).mark} size={17} />,
    run: () => void p.edits.add(thingOf(thing), t),
  });

  switch (id) {
    case "zoom":
      return make(
        [
          put("zoom", "Zoom in here"),
          { label: "Zoom in where I click", icon: icon(IconPointer), run: () => void p.auto.zoomClicks() },
          ...allOf(p, "zoom"),
          "-",
          snap,
        ],
        "Ask for zooms",
      );
    case "caption":
      return make(
        p.doc.captions.length
          ? [...captionItems(p), ...allOf(p, "caption")]
          : [
              {
                label: "Write captions",
                icon: icon(IconMessageCircle),
                run: p.writeCaptions,
              },
            ],
        "Ask about captions",
      );
    case "mic":
    case "system": {
      const volume = id === "mic" ? settings.audio_mic_volume : settings.audio_sys_volume;
      return make(
        [
          {
            label: "Volume",
            icon: icon(IconVolume),
            more: `${Math.round(volume * 100)}%`,
            sub: choices(VOLUMES, nearest(VOLUMES, volume), (v) => setVolume(p, id, v)),
          },
          {
            label: "Mute",
            icon: icon(IconVolumeOff),
            on: volume === 0,
            run: () => setShown(p, id, volume === 0),
          },
          ...quietAll(p),
          "-",
          addSound(p, t),
        ],
        "Ask about the sound",
      );
    }
    case "sound":
    case "music":
      return make([addSound(p, t), ...allOf(p, id), "-", snap], "Ask for sounds or music");
    case "layout":
      return make([put("layout", "Change the layout here"), ...allOf(p, id), "-", snap], "Ask for a layout");
    case "camera":
      return make(
        [put("camera", "Move the camera here"), ...allOf(p, id), "-", snap],
        "Ask for a camera move",
      );
    case "effect":
      return make(
        [addEffect(p, t), addGraphic(p, t), add, ...allOf(p, "effect"), "-", snap],
        "Ask for an effect or a graphic",
      );
    case "film":
      return make([...filmItems(p, t, add), "-", snap], "Ask about this part");
  }
}
