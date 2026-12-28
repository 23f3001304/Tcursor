import { useRef, useState } from "react";
import { SOUND_GROUPS, soundOf, styleOf, type SoundGroup } from "../../../shared/sound/catalog";
import { Item, Picker } from "../../controls/Controls";
import type { ShellProps } from "../../shell/shellProps";
import { findThings } from "../../timeline/add/findThings";
import { Pulled } from "../../timeline/add/Pulled";
import { useCarry } from "../../timeline/add/useCarry";
import { MUSIC_THINGS, SOUND_THINGS, thingsIn } from "../../timeline/model/soundThings";
import type { Thing } from "../../timeline/model/things";
import { Find } from "../effects/pages/Find";
import { Shelf } from "../effects/shelves/Shelf";
import { useShelves } from "../effects/shelves/useShelves";
import { Recorded } from "./Recorded";
import { SayBox } from "./say/SayBox";
import { SoundCards } from "./SoundCards";
import { useTrial } from "./useTrial";
import { WaveArt } from "./WaveArt";

type SoundShelf = "recorded" | "say" | "music" | SoundGroup;
const PLACES: { value: SoundShelf; label: string }[] = [
  { value: "recorded", label: "Recorded" },
  { value: "say", label: "Say this" },
  { value: "music", label: "Music" },
  ...SOUND_GROUPS.map((g) => ({ value: g.key, label: g.name })),
];
const EVERY: readonly Thing[] = [...MUSIC_THINGS, ...SOUND_THINGS];

const sayOf = (t: Thing): string => (styleOf(t.sound!.style) ?? soundOf(t.sound!.kind))!.say;

export function SoundPanel({ p }: { p: ShellProps }) {
  const page = useRef<HTMLDivElement>(null);
  const [mic, system] = [!!p.sound.mic, !!p.sound.system];
  const places = mic || system ? PLACES : PLACES.slice(1);
  const { here, goTo } = useShelves<SoundShelf>(page, places[0].value);
  const [query, setQuery] = useState("");
  const trials = useTrial(p.volume / 100, p.playing);
  const carry = useCarry(p.line.current, (thing, spot) => void p.edits.place(thing, spot));
  const found = query.trim() ? findThings(EVERY, query) : null;
  const cards = (label: string, things: readonly Thing[]) => (
    <SoundCards
      label={label}
      things={things}
      says={sayOf}
      trials={trials}
      carry={carry}
      onAdd={(t) => {
        trials.stop();
        void p.edits.add(t);
      }}
    />
  );
  return (
    <div ref={page} className="e-effects">
      <div className={`e-bar${found ? " wide" : ""}`}>
        <Find value={query} onChange={setQuery} among={EVERY.length} label="Find a sound" />
        {!found && <Picker value={here} options={places} onChange={goTo} ariaLabel="Go to" />}
      </div>
      {found ? (
        <Item>{found.length ? cards("Found", found) : <p>No sound by that name.</p>}</Item>
      ) : (
        <>
          {(mic || system) && (
            <Shelf of="recorded" name="Recorded">
              <Recorded settings={p.doc.settings} mic={mic} system={system} onChange={p.saveDocSettings} />
            </Shelf>
          )}
          <Shelf of="say" name="Say this">
            <SayBox p={p} trials={trials} />
          </Shelf>
          <Shelf of="music" name="Music" count={MUSIC_THINGS.length}>
            <p>Click to listen, then add it or drag it onto the timeline. It is written to fit your video.</p>
            {cards("Music", MUSIC_THINGS)}
          </Shelf>
          {SOUND_GROUPS.map((g) => (
            <Shelf key={g.key} of={g.key} name={g.name} count={thingsIn(g.key).length}>
              {cards(g.name, thingsIn(g.key))}
            </Shelf>
          ))}
        </>
      )}
      <Pulled carry={carry} art={(t) => <WaveArt wave={t.sound!.wave} />} />
    </div>
  );
}
