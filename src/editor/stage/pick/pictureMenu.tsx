import { IconCamera, IconPhoto, IconPlus, IconPointer } from "@tabler/icons-react";
import type { EditOp } from "../../../shared/edit";
import { tidy, type MenuItem, type MenuPoint, type MenuSpec } from "../../menu/types";
import { Glyph } from "../../shell/glyphs/Glyph";
import type { ShellProps } from "../../shell/shellProps";
import { clipMenu } from "../../timeline/menus/clipMenu";
import { addEffect } from "../../timeline/menus/effects/addEffect";
import { addGraphic } from "../../timeline/menus/effects/addGraphic";
import { icon } from "../../timeline/menus/parts";
import { withPicks } from "../../timeline/menus/withPicks";
import { boxAround } from "../../timeline/model/lookThings";
import { thingOf, type ThingId } from "../../timeline/model/things";
import type { PicturePress } from "./thingAt";

export function pictureMenu(p: ShellProps, { hit, aim }: PicturePress, at: MenuPoint): MenuSpec {
  if (hit.id) return clipMenu(withPicks(p, [hit.id]), p.timeMsRef.current);

  const add = (thing: ThingId, label: string, after?: (id: string) => EditOp[]): MenuItem => ({
    label,
    icon: <Glyph of={thingOf(thing).mark} size={17} />,
    run: () => void p.edits.add(thingOf(thing), undefined, { after }),
  });
  const page = (section: Parameters<typeof p.picks.openSection>[0], label: string, I: typeof IconPhoto) => ({
    label,
    icon: icon(I),
    run: () => p.picks.openSection(section),
  });

  if (hit.camera)
    return {
      title: "Camera",
      hint: "Ask about your camera",
      ask: p.ask,
      items: [
        page("camera", "Change its look", IconCamera),
        add("layout", "Change the layout here"),
        add("camera", "Move it here"),
      ],
    };

  const { frac } = hit;
  const box = frac && boxAround(frac);
  const boxed = (id: string): EditOp[] => (box ? [{ op: "update_effect", id, rect: box }] : []);
  const aimed = (id: string): EditOp[] =>
    aim ? [{ op: "update_zoom", id, target: { fixed: { x: aim[0], y: aim[1] } } }] : [];
  return {
    title: "Picture",
    hint: "Ask for a change",
    ask: p.ask,
    items: tidy([
      frac && add("zoom", "Zoom in here", aimed),
      frac && add("blur", "Blur this part", boxed),
      frac && add("highlight", "Highlight this part", boxed),
      addEffect(p, p.timeMsRef.current, box ?? undefined),
      addGraphic(p, p.timeMsRef.current),
      {
        label: "Add something else",
        icon: icon(IconPlus),
        keys: "A",
        run: () => p.lineUi.openAdd({ ...at, t: p.timeMsRef.current }),
      },
      "-",
      page("background", "Change the background", IconPhoto),
      page("cursor", "Change the cursor", IconPointer),
    ]),
  };
}
