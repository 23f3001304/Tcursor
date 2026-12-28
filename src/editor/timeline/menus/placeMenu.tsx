import {
  IconMagnet,
  IconMessageCircle,
  IconPlus,
  IconPointer,
  IconVolume,
  IconVolumeOff,
} from "@tabler/icons-react";
import { tidy, type MenuItem, type MenuPoint, type MenuSpec } from "../../menu/types";
import { Glyph } from "../../shell/glyphs/Glyph";
import type { ShellProps } from "../../shell/shellProps";
import type { TrackId } from "../model/blocks";
import { thingOf } from "../model/things";
import { TRACK_NAMES } from "../model/tracks";
import { captionItems } from "./captionItems";
import { addEffect } from "./effects/addEffect";
import { addGraphic } from "./effects/addGraphic";
import { addSound, sayHere } from "./effects/addSound";
import { filmItems, quietAll } from "./filmItems";
import { allOf, choices, icon, nearest, type Choice } from "./parts";
import { setShown, setVolume } from "./trackState";

const VOLUMES: Choice<number>[] = [
  ["Quiet", 0.5, "50%"],
  ["As recorded", 1, "100%"],
  ["Loud", 1.5, "150%"],
];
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
          sayHere(p, t),
        ],
        "Ask about the sound",
      );
    }
    case "voice":
      return make([sayHere(p, t), ...allOf(p, id), "-", snap], "Ask for something to be said");
    case "sound":
    case "music":
      return make([addSound(p, t), sayHere(p, t), ...allOf(p, id), "-", snap], "Ask for sounds or music");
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
