import { useEffect, useLayoutEffect, useMemo, useRef, useState, useSyncExternalStore } from "react";
import { useMenu } from "../menu/MenuHost";
import { isFree } from "../model/freeText";
import { useTimeStore } from "../model/timeStore";
import type { ShellProps } from "../shell/shellProps";
import { Engine } from "./engine/Engine";
import type { EngineEvents, Look } from "./engine/state";
import { menuAt } from "./menus/menuAt";
import { overBlocks, type Block, type TrackId } from "./model/blocks";
import { allMuted } from "./menus/trackState";
import { thingOf } from "./model/things";
import { useTones } from "./useTones";

const IDLE: Look = { share: 0, whole: true, moving: false, carrying: null };
const stay = () => () => {};

export const useLook = (line: Engine | null): Look =>
  useSyncExternalStore(
    line?.looks.subscribe ?? stay,
    () => line?.looks.now ?? IDLE,
    () => IDLE,
  );

function openBlock(p: ShellProps, b: Block): void {
  p.picks.openItem();
  const free = b.kind === "look" && isFree(p.doc.looks.find((k) => k.id === b.id));
  if (free || ["text", "caption", "voice"].includes(b.kind)) p.focusWords();
}

export function useLine(p: ShellProps, blocks: readonly Block[], draw: (line: Engine) => void) {
  const time = useTimeStore();
  const menu = useMenu();
  const tones = useTones();
  const canvas = useRef<HTMLCanvasElement>(null);
  const [line, setLine] = useState<Engine | null>(null);
  const events: EngineEvents = {
    seek: p.onSeek,
    pick: (ids) => p.picks.pick(ids, "line"),
    change: p.edits.change,
    order: (id, over) => void p.edits.order(id, over),
    addZoom: (span) => void p.edits.place(thingOf("zoom"), { ...span, row: 0 }),
    open: (b) => openBlock(p, b),
    menu: (at, hit, track, t) => menu.open(at, menuAt(p, hit, track, t, at)),
    draw: () => {},
  };
  const latest = useRef(events);
  latest.current = events;
  const drawn = useRef(draw);
  drawn.current = draw;
  const { line: held } = p;

  useLayoutEffect(() => {
    const call = latest;
    const made: Engine = new Engine(canvas.current!, time.get, {
      seek: (ms) => call.current.seek(ms),
      pick: (ids) => call.current.pick(ids),
      change: (changes) => call.current.change(changes),
      order: (id, over) => call.current.order(id, over),
      addZoom: (span) => call.current.addZoom(span),
      open: (b) => call.current.open(b),
      menu: (at, hit, track, t) => call.current.menu(at, hit, track, t),
      draw: () => drawn.current(made),
    });
    const off = time.subscribe(made.wake);
    held.current = made;
    setLine(made);
    return () => {
      off();
      made.destroy();
      held.current = null;
    };
  }, [time, held]);

  const { settings } = p.doc;
  const { audio_mic_volume: mic, audio_sys_volume: system } = settings;
  const shown = settings.captions.enabled;
  const { picks } = p.picks;
  const off = useMemo(() => {
    const ids: (TrackId | false)[] = [mic === 0 && "mic", system === 0 && "system", !shown && "caption"];
    const silent = (["voice", "sound", "music"] as const).filter((id) => allMuted(blocks, id));
    return new Set([...ids.filter((id): id is TrackId => !!id), ...silent]);
  }, [mic, system, shown, blocks]);
  const clicks = useMemo(() => p.clicks.map((c) => c.t), [p.clicks]);
  const { sound, film, thumbs, dur, filmed, playing, lineUi, hasWebcam } = p;
  const hints = useMemo(
    () => overBlocks(p.hints, blocks).map((h) => (h.e > dur ? { ...h, e: dur } : h)),
    [p.hints, blocks, dur],
  );
  useEffect(() => {
    line?.set({
      blocks,
      hints,
      picks: new Set(picks),
      snap: lineUi.snap,
      off,
      has: { mic: !!sound.mic, system: !!sound.system, webcam: hasWebcam },
      ...sound,
      gain: { mic, system },
      waves: film.waves,
      clicks,
      thumbs,
      dur: Math.max(1, dur),
      filmed: Math.max(1, filmed),
      playing,
      tones,
    });
  }, [
    line,
    blocks,
    hints,
    picks,
    lineUi.snap,
    off,
    sound,
    mic,
    system,
    film.waves,
    clicks,
    thumbs,
    dur,
    filmed,
    playing,
    tones,
    hasWebcam,
  ]);

  return { canvas, line, off };
}
