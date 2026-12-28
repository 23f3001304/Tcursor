import type { Block, Span, TrackId } from "../model/blocks";
import type { Change } from "../model/blockOps";
import { withSounds, tracksFor, type TrackLayout } from "../model/tracks";
import { SWEEP_MS } from "../paint/frame";
import { paintScene } from "../paint/scene";
import { Moves } from "./moves";
import type { Scene } from "./pointer/hit";
import { Pointer } from "./pointer/Pointer";
import { Reel } from "./reel";
import { EMPTY, type EngineEvents, type EngineState, Looks } from "./state";
import { boundsOf, type Box } from "./view/bounds";
import { LiveBlocks } from "./view/live";
import { Shelf } from "./view/shelf";
import { Viewport } from "./view/viewport";

const SPREAD_MS = 520;
const SEEN_PX = 60;
const TWICE_MS = 260;

export class Engine implements Scene {
  readonly view = new Viewport();
  readonly live = new LiveBlocks();
  readonly reel = new Reel(() => this.wake());
  readonly pen: CanvasRenderingContext2D;
  readonly pointer: Pointer;
  state = EMPTY;
  drop: Block | null = null;
  guide: number | null = null;
  tip: { x: number; y: number; text: string } | null = null;
  sweep = 0;
  readonly looks = new Looks();
  readonly moves = new Moves();
  readonly shelf = new Shelf();
  private working: TrackId | null = null;
  private wait = 0;
  private raf = 0;
  private last = 0;
  private dpr = 0;
  private readonly calm = matchMedia("(prefers-reduced-motion: reduce)");
  private readonly size: ResizeObserver;

  constructor(
    readonly el: HTMLCanvasElement,
    readonly time: () => number,
    public on: EngineEvents,
  ) {
    this.pen = el.getContext("2d")!;
    this.pointer = new Pointer(this);
    this.size = new ResizeObserver(() => {
      this.fit();
      this.drawNow();
    });
    this.size.observe(el);
    void document.fonts?.ready.then(() => this.wake());
  }

  destroy(): void {
    cancelAnimationFrame(this.raf);
    this.raf = -1;
    clearTimeout(this.wait);
    this.size.disconnect();
    this.pointer.destroy();
    this.looks.clear();
  }

  get still(): boolean {
    return this.calm.matches;
  }
  get blocks(): readonly Block[] {
    return this.moves.over(this.state.blocks);
  }
  get tracks(): TrackLayout {
    return this.shelf.shown;
  }

  set(patch: Partial<EngineState>): void {
    const was = this.state;
    this.state = { ...was, ...patch };
    if (patch.thumbs) this.reel.load(patch.thumbs);
    if (this.state.dur !== was.dur) {
      this.live.reset();
      this.fit();
    }
    if (patch.picks && patch.picks !== was.picks) {
      const [first] = patch.picks;
      const track = this.state.blocks.find((b) => b.id === first)?.track;
      if (track && !was.picks.has(first)) this.workIn(track, TWICE_MS);
    }
    this.wake();
  }

  workIn(id: TrackId | null, after = 0): void {
    clearTimeout(this.wait);
    const go = () => {
      this.working = id;
      this.wake();
    };
    if (after) this.wait = window.setTimeout(go, after);
    else go();
  }

  async commit(changes: Change[]): Promise<void> {
    const ask = this.moves.ask(changes.map((c) => c.to));
    const blocks = await this.on.change(changes).catch(() => null);
    if (blocks) this.state = { ...this.state, blocks };
    this.moves.settle(ask);
    this.wake();
  }

  show({ s, e }: Span): void {
    if (e > s && (e - s) * this.view.toScale < SEEN_PX) this.view.reveal(s, e, 0.14);
    else this.view.bringIn(s);
    this.wake();
  }
  scan(): void {
    this.sweep = this.still ? 0 : performance.now();
    this.wake();
  }

  bounds(ids: ReadonlySet<string>): Box | null {
    return boundsOf(ids, this.live, this.tracks, this.view);
  }

  wake = (): void => {
    this.raf ||= requestAnimationFrame(this.tick);
  };

  // INVARIANT: giving a canvas a new size empties it, so a resize has to draw before the browser
  // shows the frame. Waiting for `wake` leaves the timeline blank for one frame per step.
  private drawNow(): void {
    cancelAnimationFrame(this.raf);
    this.tick(performance.now());
  }

  private fit(): void {
    const { clientWidth: w, clientHeight: h } = this.el;
    if (!w || !h) return;
    this.dpr = devicePixelRatio;
    const [wide, high] = [Math.round(w * this.dpr), Math.round(h * this.dpr)];
    if (this.el.width !== wide) this.el.width = wide;
    if (this.el.height !== high) this.el.height = high;
    this.view.resize(w, h, Math.max(1, this.state.dur));
    this.wake();
  }

  private arrange(dt: number): boolean {
    const { view, shelf, drop } = this;
    const blocks = withSounds(drop ? [...this.blocks, drop] : this.blocks, this.state.hints);
    const ids = tracksFor(blocks, this.state.has, drop?.track);
    const how = { held: !!(this.pointer.hold || drop), still: this.still };
    shelf.plan(blocks, ids, { room: view.room, open: this.working }, how);
    const moved = shelf.step(dt);
    const { all, tall } = shelf.goal;
    view.bottom = Math.max(0, tall - view.room);
    const at = view.bottom ? all.find((t) => t.id === this.working) : null;
    if (at && moved) view.rollIn(at.y, at.h);
    view.clampY();
    return moved;
  }

  private tick = (now: number): void => {
    this.raf = 0;
    if (devicePixelRatio !== this.dpr) this.fit();
    const { view, state, pointer } = this;
    const dt = Math.min(1 / 30, Math.max(0, now - this.last) / 1000);
    this.last = now;
    let busy = pointer.nudge(dt);
    busy = view.step(dt).moved || busy;
    if (state.playing && !pointer.hold && view.follow(this.time())) busy = true;
    busy = this.arrange(dt) || busy;
    const across = (t: number) => Math.max(0, Math.min(1, view.x(t) / view.w));
    const settling = this.live.settle({
      blocks: this.blocks,
      hints: state.hints,
      held: pointer.heldIds,
      hovered: pointer.hovered,
      now,
      dt,
      scale: view.scale,
      still: this.still,
      delay: (b, hint, fresh) => {
        if (hint) return this.sweep ? Math.max(0, this.sweep + across(b.s) * SWEEP_MS - now) : 0;
        return fresh > 3 ? across(b.s) * SPREAD_MS : 0;
      },
    });
    const sweeping = this.sweep > 0 && now - this.sweep < SWEEP_MS + 200;
    paintScene(this, now, this.dpr);
    this.on.draw();
    const moving = !!pointer.hold?.moved;
    this.looks.tell({ share: view.share, whole: view.whole, moving, carrying: this.drop?.track ?? null });
    if (busy || settling || sweeping) this.wake();
  };
}
