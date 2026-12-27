import { Fragment, useRef, useState } from "react";
import type { EditDoc } from "../../../shared/edit";
import { entryOf } from "../../../shared/looks/catalog";
import { textOf } from "../../../shared/words/recipes";
import { Item, Picker, SwitchRow } from "../../controls/Controls";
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
import { Shelf } from "./shelves/Shelf";
import { partsOf, shelfName, shelfOf, SHELVES, type ShelfKey } from "./shelves/shelves";
import { useShelves } from "./shelves/useShelves";
import { YoursPage } from "./yours/YoursPage";

const QUIET: Thing = {
  ...PIECES[1],
  name: "Cut silence",
  hint: "Take out every quiet part",
  words: "quiet pauses",
};
const ALL: readonly Thing[] = [...THINGS, ...PIECES, QUIET, ...EVERY_LOOK];
const SPOTLIGHT = "Spotlight all the time";
const on = (key: ShelfKey) => ALL.filter((t) => shelfOf(t) === key);
const PLACES = SHELVES.map((s) => ({
  ...s,
  badge: on(s.value).length ? `${on(s.value).length}` : undefined,
}));

const saysOf = (t: Thing): string =>
  t.made?.say ?? ((t.id === "look" && (t.like ? textOf(t.like) : entryOf(t.look!))?.say) || t.hint);

export function EffectsPanel({ p, picture }: { p: ShellProps; picture: string }) {
  const { settings, looks } = p.doc;
  const page = useRef<HTMLDivElement>(null);
  const { here, goTo } = useShelves<ShelfKey>(page, SHELVES[0].value);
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
    ? findThings([...ALL, ...own.map(keptThing)], query).map((t) => ({
        ...card(t),
        sub: shelfName(shelfOf(t)),
      }))
    : null;
  const gallery = (part: { name: string; things: readonly Thing[] }, small = false) => (
    <Gallery key={part.name} small={small} label={part.name} cards={part.things.map(card)} carry={carry} />
  );
  const inside = (key: ShelfKey) => {
    if (key === "yours")
      return <YoursPage p={p} own={own} write={write} pics={pics} carry={carry} onAdd={(t) => void add(t)} />;
    if (key === "colour")
      return <LookFields grade={settings.grade} picture={picture} onChange={(grade) => save({ grade })} />;
    const parts = partsOf(key, on(key));
    if (parts.length > 1)
      return parts.map((part) => (
        <Fragment key={part.name}>
          <h4>{part.name}</h4>
          {gallery(part)}
        </Fragment>
      ));
    return (
      <>
        {key === "basics" && <p>Click, or drag onto the timeline.</p>}
        {gallery(parts[0], key === "basics")}
        {key === "point-out" && (
          <SwitchRow
            label={SPOTLIGHT}
            hint="Follows the cursor from start to end"
            on={settings.clickfx.spotlight}
            onChange={spotlight}
          />
        )}
      </>
    );
  };
  return (
    <div ref={page} className="e-effects">
      <div className={`e-bar${found ? " wide" : ""}`}>
        <Find value={query} onChange={setQuery} among={ALL.length + own.length} />
        {!found && <Picker value={here} options={PLACES} onChange={goTo} ariaLabel="Go to" />}
      </div>
      {found ? (
        <Item>
          {found.length ? (
            <Gallery label="Found" cards={found} carry={carry} />
          ) : (
            <p>No effect by that name.</p>
          )}
        </Item>
      ) : (
        <>
          <WholeList p={p} spotlightOff={() => spotlight(false)} />
          {SHELVES.map(({ value, label }) => (
            <Shelf key={value} of={value} name={label} count={on(value).length || undefined}>
              {inside(value)}
            </Shelf>
          ))}
        </>
      )}
      <Pulled carry={carry} art={(t) => <ThingArt of={t} pics={pics} />} />
    </div>
  );
}
