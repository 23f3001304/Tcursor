import type { Block } from "../../model/blocks";
import { RULER } from "../../model/tracks";
import type { Engine } from "../Engine";
import { WheelReader } from "../view/wheel";
import { emptySpot, hitAt, trackAt } from "./hit";
import { dragHold, edgeRoll, show, type Base, type Hold } from "./holds";

const NONE: Block[] = [];
const NO_IDS: ReadonlySet<string> = new Set();

export class Pointer {
  hold: Hold | null = null;
  over: { x: number; y: number } | null = null;
  hovered: string | null = null;
  private readonly wheel = new WheelReader();
  private readonly off = new AbortController();

  constructor(private readonly line: Engine) {
    const { el } = line;
    const at = { signal: this.off.signal };
    el.addEventListener("pointerdown", this.down, at);
    el.addEventListener("pointermove", this.move, at);
    el.addEventListener("pointerup", this.up, at);
    el.addEventListener("pointercancel", () => this.cancel(), at);
    el.addEventListener("lostpointercapture", () => this.cancel(), at);
    el.addEventListener("pointerleave", () => this.hold || this.leave(), at);
    el.addEventListener("dblclick", this.twice, at);
    el.addEventListener("contextmenu", this.menu, at);
    (el.closest(".e-tracks") ?? el).addEventListener("wheel", this.roll as EventListener, {
      ...at,
      passive: false,
    });
  }
  destroy(): void {
    this.off.abort();
  }

  get origin(): Block[] {
    return this.hold && "from" in this.hold && this.hold.moved ? this.hold.from : NONE;
  }
  get heldIds(): ReadonlySet<string> {
    return this.origin.length ? new Set(this.origin.map((b) => b.id)) : NO_IDS;
  }
  at(e: { clientX: number; clientY: number }): { x: number; y: number } {
    const box = this.line.el.getBoundingClientRect();
    return { x: e.clientX - box.left, y: e.clientY - box.top };
  }

  private leave(): void {
    this.over = this.hovered = null;
    this.line.wake();
  }

  private down = (e: PointerEvent): void => {
    if (e.button > 1 || this.hold) return;
    e.preventDefault();
    const { line } = this;
    const { view } = line;
    (document.activeElement as HTMLElement | null)?.blur?.();
    line.el.setPointerCapture(e.pointerId);
    view.hold();
    const p = (this.over = this.at(e));
    const base: Base = { ...p, t0: view.t(p.x), v0: p.y - RULER + view.y, moved: false };
    const pan = (): Hold => ({ kind: "pan", ...base, at0: view.at, y0: view.y, trail: [] });
    if (e.button === 1) this.hold = pan();
    else if (p.y < RULER) {
      this.hold = { kind: "seek", ...base };
      this.drag(p);
    } else this.hold = this.take(base, e.shiftKey || e.ctrlKey || e.metaKey) ?? pan();
    if (this.hold.kind === "pan" && !view.still) line.el.style.cursor = "grabbing";
    line.wake();
  };

  private take(base: Base, many: boolean): Hold | null {
    const { line } = this;
    const { picks } = line.state;
    const hit = hitAt(line, base.x, base.y);
    if (!hit) return many ? { kind: "box", ...base, keep: picks } : null;
    const { block: lead, part } = hit;
    if (lead.kind === "trim") return { kind: part, ...base, lead, from: [lead], alone: true };
    const ids = new Set(many || picks.has(lead.id) ? picks : []);
    const alone = !many;
    if (many && ids.has(lead.id)) ids.delete(lead.id);
    else ids.add(lead.id);
    line.on.pick([...ids]);
    if (part === "move" && lead.kind === "clip") return { kind: "order", ...base, lead, over: null };
    const from = part === "move" ? line.blocks.filter((b) => ids.has(b.id) && b.kind === lead.kind) : [lead];
    return { kind: part, ...base, lead, from: from.some((b) => b.id === lead.id) ? from : [lead], alone };
  }

  private move = (e: PointerEvent): void => {
    const p = this.at(e);
    if (this.hold) return this.drag(p);
    this.over = p;
    const { line } = this;
    const hit = hitAt(line, p.x, p.y);
    this.hovered = hit?.block.id ?? null;
    const plain = p.y < RULER || line.view.still || emptySpot(line, p.x, p.y);
    line.el.style.cursor = hit ? (hit.part === "move" ? "default" : "ew-resize") : plain ? "default" : "grab";
    line.wake();
  };

  private drag(p: { x: number; y: number }): void {
    if (!this.hold) return;
    this.over = p;
    dragHold(this.line, this.hold, p);
    this.line.wake();
  }

  private end(): void {
    this.hold = null;
    this.line.guide = this.line.tip = null;
    this.line.el.style.cursor = "default";
    this.line.wake();
  }

  private up = (e: PointerEvent): void => {
    const { line, hold: h } = this;
    if (!h) return;
    const moved = h.moved && "from" in h ? line.blocks.filter((b) => this.heldIds.has(b.id)) : NONE;
    this.end();
    if (h.kind === "pan" && h.moved) return this.fling(h.trail);
    if (e.button === 1) return;
    if (h.kind === "pan" || (h.kind === "box" && !h.moved)) return this.click(h);
    if (h.kind === "order") {
      if (h.over) line.on.order(h.lead.id, h.over);
      else if (!h.moved) show(line, h);
    }
    if (!("from" in h)) return;
    if (h.moved)
      void line.commit(h.from.map((from) => ({ from, to: moved.find((b) => b.id === from.id) ?? from })));
    else if (h.alone && h.lead.kind !== "trim") {
      line.on.pick([h.lead.id]);
      show(line, h);
    }
  };

  private fling(trail: { x: number; y: number; at: number }[]): void {
    const [a, b] = [trail[0], trail[trail.length - 1]];
    const secs = a && b ? (b.at - a.at) / 1000 : 0;
    if (secs > 0.008 && performance.now() - b.at < 60 && !this.line.still)
      this.line.view.throwBy((a.x - b.x) / secs, (a.y - b.y) / secs);
  }

  private click(h: Hold): void {
    const { line } = this;
    if (h.kind === "box") return line.on.pick([...h.keep]);
    const free = emptySpot(line, h.x, h.y);
    if (free) return line.on.addZoom(free);
    line.on.pick([]);
    if (trackAt(line, h.y)) line.on.seek(line.view.time(h.x));
  }

  cancel(): boolean {
    const { hold: h, line } = this;
    if (!h) return false;
    this.end();
    if ("from" in h) line.moves.settle();
    if (h.kind === "box") line.on.pick([...h.keep]);
    return true;
  }

  private twice = (e: MouseEvent): void => {
    const p = this.at(e);
    const hit = hitAt(this.line, p.x, p.y);
    if (hit) this.line.on.open(hit.block);
  };
  private menu = (e: MouseEvent): void => {
    e.preventDefault();
    this.cancel();
    const { line } = this;
    const p = this.at(e);
    const hit = hitAt(line, p.x, p.y);
    if (hit && hit.block.kind !== "trim" && !line.state.picks.has(hit.block.id)) line.on.pick([hit.block.id]);
    if (!hit) line.on.pick([]);
    line.on.menu({ x: e.clientX, y: e.clientY }, hit, trackAt(line, p.y)?.id ?? null, line.view.time(p.x));
  };
  private roll = (e: WheelEvent): void => {
    e.preventDefault();
    const { view, wake } = this.line;
    const go = this.wheel.read(e);
    if (go.kind === "zoom") {
      const { x } = this.at(e);
      view.zoomTo(view.toScale * go.by, view.t(x), x);
    } else {
      view.throwBy(0, 0);
      view.slideBy(go.px);
    }
    wake();
  };

  nudge(dt: number): boolean {
    const { hold, over, line } = this;
    if (!hold || !over || !edgeRoll(line, hold, over, dt)) return false;
    this.drag(over);
    return true;
  }
}
