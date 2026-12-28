import type { Engine } from "../engine/Engine";
import { emptySpot } from "../engine/pointer/hit";
import type { Live } from "../engine/view/live";
import { rowsUsed, RULER } from "../model/tracks";
import { drawBlock, drawDashed } from "./blocks";
import { drawCarried, drawClicks, drawFilm, type FilmLook } from "./film";
import {
  drawBeds,
  drawGhost,
  drawLine,
  drawMarquee,
  drawPlayhead,
  drawRuler,
  drawSweep,
  SWEEP_MS,
} from "./frame";
import { spot, type Paint } from "./pen";
import { drawWave } from "./wave";

const isFilm = (v: Live) => v.b.kind === "clip" || v.b.kind === "trim";

function drawDrop(p: Paint, { drop }: Engine): void {
  const at = drop && spot(p, drop.track, drop.row);
  if (!drop || !at) return;
  const x = p.view.x(drop.s);
  const w = Math.max(10, (drop.e - drop.s) * p.view.scale);
  drawDashed(p, drop, { x, y: at.y + 1, w, h: at.h - 2, r: 6 });
}

export function paintScene(line: Engine, now: number, dpr: number): void {
  const { pen, view, tracks, state, pointer } = line;
  const { hold, over } = pointer;
  const p: Paint = { pen, view, tracks, now, tones: state.tones, filmed: state.filmed };
  const all = [...line.live.all.values()];
  const look: FilmLook = {
    clips: all.filter((v) => v.b.kind === "clip"),
    trims: all.filter((v) => v.b.kind === "trim"),
    picks: state.picks,
    carried:
      hold?.kind === "order" && hold.moved && over
        ? { id: hold.lead.id, dx: over.x - hold.x, over: hold.over }
        : null,
  };
  const playhead = line.time();

  pen.setTransform(dpr, 0, 0, dpr, 0, 0);
  pen.clearRect(0, 0, view.w, view.h);
  pen.textBaseline = "middle";
  pen.textAlign = "left";
  pen.save();
  pen.beginPath();
  pen.rect(0, RULER, view.w, view.h - RULER);
  pen.clip();
  drawBeds(p, rowsUsed(line.blocks, "effect"));
  drawFilm(p, line.reel, look);
  drawClicks(p, state.clicks);
  const wave = { playhead, playing: state.playing };
  drawWave(p, "mic", { ...wave, sound: state.mic, gain: state.gain.mic });
  drawWave(p, "system", { ...wave, sound: state.system, gain: state.gain.system });
  const blocks = all.filter((v) => !isFilm(v));
  const paint = (v: Live, picked: boolean) => {
    const dim = state.off.has(v.b.track) || !!v.b.muted;
    drawBlock(p, v, { picked, dim, wave: state.waves[v.b.id] });
  };
  for (const v of blocks) if (!state.picks.has(v.b.id)) paint(v, false);
  for (const v of blocks) if (state.picks.has(v.b.id)) paint(v, true);
  drawDrop(p, line);
  if (line.sweep && now - line.sweep < SWEEP_MS + 150) drawSweep(p, line.sweep);
  const free = !hold && over && !line.drop ? emptySpot(line, over.x, over.y) : null;
  if (free) drawGhost(p, free);
  drawCarried(p, line.reel, look);
  if (hold?.kind === "box" && hold.moved && over)
    drawMarquee(p, view.x(hold.t0), hold.v0 + RULER - view.y, over.x, over.y);
  pen.restore();

  drawRuler(p);
  if (line.guide !== null) drawLine(p, line.guide, state.tones.guide, 1);
  if (!hold && over && over.y < RULER && over.x >= view.x(0))
    drawLine(p, view.time(over.x), state.tones.marquee.line, 1);
  drawPlayhead(p, playhead);
}
