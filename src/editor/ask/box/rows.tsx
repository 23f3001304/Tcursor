import type { ReactNode } from "react";
import { IconAdjustments, IconMessageCircle, IconPlus } from "@tabler/icons-react";
import type { ShellProps } from "../../shell/shellProps";
import { SECTIONS } from "../../shell/side/sections";
import { findThings } from "../../timeline/add/findThings";
import { assetsNow } from "../../hooks/assets/assets";
import { assetThing, GRAPHIC_THINGS } from "../../timeline/model/graphicThings";
import { EVERY_LOOK, wantsWords } from "../../timeline/model/lookThings";
import { MUSIC_THINGS, SOUND_THINGS } from "../../timeline/model/soundThings";
import { keyOf, thingsFor, type Thing } from "../../timeline/model/things";
import { findSettings } from "../words/find";
import { ideasFor } from "../words/ideas";
import { showSetting } from "./showSetting";

export interface AskRow {
  id: string;
  label: string;
  more?: string;
  icon: ReactNode;
  run: () => void;
}

const MOST_SETTINGS = 4;
const MOST_THINGS = 3;
const talk = <IconMessageCircle size={17} stroke={1.7} />;

export function askRows(p: ShellProps, query: string): AskRow[] {
  const said = query.trim();
  if (!said)
    return ideasFor(p.picks.picked, {
      quiet: p.quiet.length > 0,
      captions: p.doc.captions.length > 0,
      asset: assetsNow()[0]?.name,
    }).map((label) => ({ id: label, label, icon: talk, run: () => p.ask(label) }));
  const add = /^add\b/i.test(said) ? said.slice(3).trim() : said;
  const toAdd = (t: Thing): AskRow => ({
    id: `add-${keyOf(t)}`,
    label: `Add ${t.name.toLowerCase()}`,
    more: t.hint,
    icon: <IconPlus size={17} />,
    run: () => void p.edits.add(t).then((ids) => ids.length && wantsWords(t) && p.focusWords()),
  });
  const meant = (t: Thing) => t.name.toLowerCase().startsWith(add.toLowerCase());
  const all = [
    ...thingsFor(p.hasWebcam),
    ...assetsNow().map(assetThing),
    ...EVERY_LOOK,
    ...GRAPHIC_THINGS,
    ...MUSIC_THINGS,
    ...SOUND_THINGS,
  ];
  const things = findThings(all, add).slice(0, MOST_THINGS);
  const settings = findSettings(said, p.hasWebcam)
    .slice(0, MOST_SETTINGS)
    .map((s): AskRow => ({
      id: `${s.section}-${s.name}`,
      label: s.name,
      more: SECTIONS.find((q) => q.id === s.section)?.label,
      icon: <IconAdjustments size={17} stroke={1.7} />,
      run: () => showSetting(s, p.picks.openSection),
    }));
  const ask: AskRow = { id: "ask", label: `Ask for “${said}”`, icon: talk, run: () => p.ask(said) };
  const found = [
    ...things.filter(meant).map(toAdd),
    ...settings,
    ...things.filter((t) => !meant(t)).map(toAdd),
  ];
  return said.split(/\s+/).length > 2 || !found.length ? [ask, ...found] : [...found, ask];
}
