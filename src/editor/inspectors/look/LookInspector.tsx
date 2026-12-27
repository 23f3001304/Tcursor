import { GRAPHIC } from "../../../shared/art/ready";
import { entryOf, LOOKS } from "../../../shared/looks/catalog";
import { isChanged, settingsShown, valueOf } from "../../../shared/looks/look";
import type { Look, LookChange, LookValue, Rect4 } from "../../../shared/looks/types";
import { Btn, Item, Picker, Slider, SwitchRow } from "../../controls/Controls";
import type { LookEdits } from "../../hooks/edits/makeLooks";
import { pct, type ItemProps } from "../parts/item";
import { Times } from "../parts/Times";
import { CoverNote } from "./fields/CoverNote";
import { Moments } from "./fields/Moments";
import { Place } from "./fields/Place";
import { Setting } from "./fields/Setting";
import { canStand } from "./stand/stand";
import { StandFields } from "./stand/StandFields";

export interface LookPageProps extends ItemProps {
  look: Look;
  looks: readonly Look[];
  edits: LookEdits;
  thumbs: readonly string[];
  dur: number;
  now: () => number;
  mid: () => Rect4;
  onSeek: (ms: number) => void;
  onRemove: () => void;
}

export const swapsFor = (key: string) => {
  const e = entryOf(key);
  return LOOKS.filter((o) => o.key !== GRAPHIC && o.group === e?.group && o.place === e.place);
};

export function LookInspector(p: LookPageProps) {
  const { look, looks, ids, room, onApply, edits } = p;
  const entry = entryOf(look.look);
  if (!entry)
    return (
      <Item>
        <p>This version of TCursor does not know this effect, so it is not shown.</p>
        <Btn kind="soft" onClick={p.onRemove}>
          Remove
        </Btn>
      </Item>
    );
  const one = ids.length === 1;
  const send = (change: LookChange) => onApply({ op: "update_look", id: look.id, ...change });
  const upd = (change: LookChange) => void send(change);
  const set = (key: string) => (v: LookValue) => send({ set: { [key]: v } });
  const shown = settingsShown(entry, look.set);
  const words = shown.filter((s) => s.kind === "words");
  const rest = shown.filter((s) => s.kind !== "words");
  const field = (s: (typeof shown)[number]) => (
    <Setting key={s.key} s={s} value={valueOf(look.set, s)} onChange={set(s.key)} />
  );
  return (
    <>
      <Item>
        <p>{entry.say}</p>
      </Item>
      {one && <CoverNote look={look} looks={looks} onFront={() => void edits.front(look.id)} />}
      {words.length > 0 && <Item>{words.map(field)}</Item>}
      {(rest.length > 0 || !entry.steady) && (
        <Item>
          {!entry.steady && (
            <Slider
              min={0}
              max={100}
              step={1}
              value={Math.round(look.strength * 100)}
              onChange={(v) => upd({ strength: v / 100 })}
              label="Strength"
              formatValue={pct}
            />
          )}
          {rest.map(field)}
        </Item>
      )}
      {one && canStand(entry) && <StandFields look={look} entry={entry} send={send} />}
      {one && (entry.needs.includes("rect") || entry.needs.includes("parts")) && (
        <Item>
          <Place look={look} entry={entry} mid={p.mid} upd={upd} />
        </Item>
      )}
      {one && entry.needs.includes("stills") && (
        <Item>
          <Moments
            stills={look.stills ?? []}
            thumbs={p.thumbs}
            dur={p.dur}
            now={p.now}
            onSeek={p.onSeek}
            onChange={(stills) => upd({ stills })}
          />
        </Item>
      )}
      {one && entry.place !== "cut" && (
        <Item>
          <SwitchRow
            label="Whole video"
            hint={look.whole ? "On from start to end" : undefined}
            on={look.whole}
            onChange={(on) => void edits.setWhole(look.id, on)}
          />
          <Times
            s={look.start_ms}
            e={look.end_ms}
            room={look.whole ? null : room}
            onStart={(start_ms) => upd({ start_ms })}
            onEnd={(end_ms) => upd({ end_ms })}
          />
        </Item>
      )}
      <Item>
        <Picker
          value={look.look}
          options={swapsFor(look.look).map((o) => ({ value: o.key, label: o.name, title: o.say }))}
          onChange={(key) => void edits.swap(ids, key)}
          ariaLabel="Swap for another effect"
          label="Swap for another"
        />
        <div className="e-pair">
          <Btn kind="soft" disabled={one && !isChanged(look)} onClick={() => void edits.reset(ids)}>
            Reset
          </Btn>
          <Btn kind="soft" onClick={p.onRemove}>
            Remove
          </Btn>
        </div>
      </Item>
    </>
  );
}
