import { useState } from "react";
import type { EditDoc } from "../../../shared/edit";
import { entryOf } from "../../../shared/looks/catalog";
import { textOf } from "../../../shared/words/recipes";
import { Item, Segmented, SwitchRow } from "../../controls/Controls";
import { useAppSettings } from "../../hooks/doc/useAppSettings";
import type { ShellProps } from "../../shell/shellProps";
import { findThings } from "../../timeline/add/findThings";
import { Pulled } from "../../timeline/add/Pulled";
import { useCarry } from "../../timeline/add/useCarry";
import { EVERY_LOOK, keptThing, wantsWords } from "../../timeline/model/lookThings";
import { keyOf, PIECES, THINGS, type Thing } from "../../timeline/model/things";
import { TimeArt } from "./EffectArt";
import { Gallery, type Card } from "./gallery/Gallery";
import { ThingArt, useStills } from "./gallery/ThingArt";
import { LookFields } from "./LookFields";
import { Find } from "./pages/Find";
import { WholeList } from "./pages/WholeList";
import { YoursPage } from "./yours/YoursPage";
import { sectionsOf, SPOTLIGHT, tabName, tabOf, TABS, useTab, type EffectTab } from "./tabs";

const QUIET: Thing = {
  ...PIECES[1],
  name: "Cut silence",
  hint: "Take out every quiet part",
  words: "quiet pauses",
};
const ALL: readonly Thing[] = [...THINGS, ...PIECES, QUIET, ...EVERY_LOOK];
const inTab = (tab: EffectTab) => ALL.filter((t) => tabOf(t) === tab);

const saysOf = (t: Thing): string =>
  t.made?.say ?? ((t.id === "look" && (t.like ? textOf(t.like) : entryOf(t.look!))?.say) || t.hint);

const isTime = (t: Thing): boolean => t.kind === "speed" || t.kind === "cut";

export function EffectsPanel({ p, picture }: { p: ShellProps; picture: string }) {
  const { settings, looks } = p.doc;
  const [tab, setTab] = useTab();
  const [query, setQuery] = useState("");
  const pics = useStills(p);
  const { app, write } = useAppSettings();
  const own = app?.own_effects ?? [];
  const save = (patch: Partial<EditDoc["settings"]>) => p.saveDocSettings({ ...settings, ...patch });
  const spotlight = (on: boolean) => save({ clickfx: { ...settings.clickfx, spotlight: on } });
  const made = (thing: Thing, ids: readonly string[]) => {
    if (ids.length && wantsWords(thing)) p.focusWords();
  };
  const carry = useCarry(p.line.current, (thing, spot) => {
    void p.edits.place(thing, spot).then((ids) => made(thing, ids));
  });
  const add = async (t: Thing) => {
    if (t.kind === "speed" || t.kind === "cut") return p.edits.piece(t.kind);
    made(t, await p.edits.add(t));
  };
  const card = (t: Thing): Card => ({
    key: keyOf(t),
    name: t.name,
    title: saysOf(t),
    art: <ThingArt of={t} pics={pics} />,
    run: () => void add(t),
    thing: t,
    on: t.id === "look" && !t.like && !t.made ? looks.some((k) => k.whole && k.look === t.look) : undefined,
    ...(t === QUIET && {
      key: "quiet",
      art: <TimeArt of="quiet" />,
      run: () => void p.auto.cutQuiet(),
      thing: undefined,
    }),
  });
  const found = query.trim()
    ? findThings([...ALL, ...own.map(keptThing)], query).map((t) => ({ ...card(t), sub: tabName(tabOf(t)) }))
    : null;
  return (
    <>
      <Item>
        <Find value={query} onChange={setQuery} />
        {!found && (
          <Segmented
            value={tab}
            options={TABS}
            onChange={setTab}
            ariaLabel="Kinds of effects"
            columns={3}
            lead
          />
        )}
      </Item>
      {!found && <WholeList p={p} spotlightOff={() => spotlight(false)} />}
      {found && (
        <Item>
          {found.length ? (
            <Gallery label="Found" cards={found} carry={carry} />
          ) : (
            <p>No effect by that name.</p>
          )}
        </Item>
      )}
      {!found && tab === "yours" && (
        <YoursPage p={p} own={own} write={write} pics={pics} carry={carry} onAdd={(t) => void add(t)} />
      )}
      {!found &&
        tab !== "basics" &&
        tab !== "yours" &&
        sectionsOf(tab, inTab(tab)).map((part, _, all) => (
          <Item key={part.name}>
            {all.length > 1 && <h3>{part.name}</h3>}
            <Gallery label={part.name} cards={part.things.map(card)} carry={carry} />
          </Item>
        ))}
      {!found && tab === "point-out" && (
        <Item>
          <SwitchRow
            label={SPOTLIGHT}
            hint="Follows the cursor from start to end"
            on={settings.clickfx.spotlight}
            onChange={spotlight}
          />
        </Item>
      )}
      {!found && tab === "basics" && (
        <>
          <Item>
            <p>Click, or drag onto the timeline.</p>
            <Gallery
              small
              label="Basics"
              cards={inTab("basics")
                .filter((t) => !isTime(t))
                .map(card)}
              carry={carry}
            />
          </Item>
          <Item>
            <h3>Time</h3>
            <Gallery small label="Time" cards={inTab("basics").filter(isTime).map(card)} carry={carry} />
          </Item>
          <LookFields grade={settings.grade} picture={picture} onChange={(grade) => save({ grade })} />
        </>
      )}
      <Pulled carry={carry} art={(t) => <ThingArt of={t} pics={pics} />} />
    </>
  );
}
