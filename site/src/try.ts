import { $, boxOf, clamp, mix, still, type Box } from "./maths";
import { TALL, WIDE, type Stage, type View } from "./stage/Stage";
import { example, Replay, type Press, type Take } from "./stage/take";
import type { Tide } from "./stage/tide";
import type { Spot } from "./sea";

const LONG = 6;
const HOLD = 0.9;
const WATCHES = 5;

const WHOLE = { x: WIDE / 2, y: TALL / 2 };

const EXAMPLE = [
  { t: 0, x: 760, y: 520 },
  { t: 1.2, x: 150, y: 254, key: "b2" },
  { t: 2.5, x: 640, y: 330 },
  { t: 3.7, x: 1130, y: 672, key: "plan" },
  { t: 5.1, x: 1220, y: 76, key: "unit" },
  { t: 6, x: 900, y: 210 },
];

const say = {
  back: ["Same six seconds", "Your pointer runs smoothly now and every click has a zoom. Switch to Raw to see what you really did."],
  shown: ["Six seconds, finished", "TCursor redrew the shaky pointer and made a zoom of every click. Now do your own."],
};

/** The visitor records their own pointer, and gets it back finished. */
export class TryIt {
  private take: Take | null = null;
  private began = 0;
  private replay: Replay | null = null;
  private clock = 0;
  private framed = 0;
  private wants = 1;
  private waited = 0;
  private done = 0;
  private place: Box | null = null;
  private readonly scene = $("try").querySelector(".tryit")!;

  constructor(
    private readonly stage: Stage,
    private readonly tide: Tide,
  ) {
    $("rec").onclick = () => (this.take ? this.finish() : this.start());
    $("again").onclick = () => this.start();
    $("which").onclick = (e) => {
      const v = (e.target as HTMLElement).closest("button")?.dataset.v;
      if (v) this.want(v === "done" ? 1 : 0);
    };
    const { host } = stage;
    const part = (e: Event) => (e.target as HTMLElement).closest<HTMLElement>("[data-k]")?.dataset.k ?? null;
    const note = (e: PointerEvent) => {
      if (this.take) for (const one of e.getCoalescedEvents?.() ?? [e]) this.sample(one.clientX, one.clientY);
    };
    host.addEventListener("pointermove", note);
    host.addEventListener("pointerdown", (e) => {
      if (!this.take) return;
      note(e);
      const key = part(e);
      this.take.presses.push({ t: this.now(), ...stage.toApp(e.clientX, e.clientY), key } as Press);
      tide.press(key);
    });
    host.addEventListener("click", (e) => {
      if (!this.take && !this.replay) tide.press(part(e));
    });
  }

  private want(framed: 0 | 1): void {
    this.wants = framed;
    $("which")
      .querySelectorAll("button")
      .forEach((b) => b.setAttribute("aria-pressed", `${(b.dataset.v === "done") === (framed === 1)}`));
  }

  private now(): number {
    return (performance.now() - this.began) / 1000;
  }

  private sample(x: number, y: number): void {
    this.take!.samples.push({ t: this.now(), ...this.stage.toApp(x, y) });
  }

  private set(name: "is-taking" | "is-back" | null): void {
    this.scene.classList.toggle("is-back", name === "is-back");
    this.stage.host.classList.toggle("is-taking", name === "is-taking");
  }

  private start(): void {
    this.replay = this.place = null;
    this.tide.reset();
    this.began = performance.now();
    this.take = { length: LONG, samples: [], presses: [] };
    this.framed = 0;
    this.set("is-taking");
  }

  private finish(): void {
    const take = this.take!;
    this.take = null;
    take.length = clamp(this.now(), 1, LONG);
    if (take.samples.length < 8) return this.show(example(EXAMPLE, LONG), say.shown);
    this.show(take, say.back);
  }

  private show(take: Take, [title, words]: string[]): void {
    this.replay = new Replay(take);
    this.place = null;
    this.clock = this.framed = 0;
    this.want(1);
    $("try-title").textContent = title;
    $("try-words").textContent = words;
    $("again").textContent = words === say.back[1] ? "Again" : "Record yours";
    $("track").innerHTML = this.replay.blocks
      .map((b) => `<b style="left:${(b.from / take.length) * 100}%;width:${((b.to - b.from) / take.length) * 100}%">Zoom</b>`)
      .join("");
    this.set("is-back");
  }

  /** The page moved on. A take that is running is dropped. */
  leave(): void {
    if (this.take) this.set(null);
    this.take = null;
    this.waited = 0;
  }

  /** The page came back: the window is ours again. */
  back(): void {
    this.clock = this.done = 0;
    this.framed = 1;
    this.tide.reset();
  }

  /** `ready` while the scene stands still on the screen, `going` once the page moves towards the editor. */
  view(dt: number, ready: boolean, going: boolean): View {
    if (this.take) return this.record();
    this.waited = ready && !this.replay ? this.waited + dt : 0;
    if (this.waited > WATCHES && !still && !this.stage.host.matches(":hover")) this.show(example(EXAMPLE, LONG), say.shown);
    const goal = going ? 1 : this.replay ? this.wants : 0;
    this.framed = still ? goal : this.framed + (goal - this.framed) * (1 - Math.exp(-6 * dt));
    return this.replay ? this.play(dt) : { framed: this.framed, zoom: 1, look: WHOLE };
  }

  private record(): View {
    const t = this.now();
    const last = this.take!.samples[this.take!.samples.length - 1];
    $("clock").textContent = `00:0${Math.max(0, Math.ceil(LONG - t))}`;
    $("bars")
      .querySelectorAll("i")
      .forEach((el, i) => {
        el.style.transform = `scaleY(${0.25 + 0.7 * Math.abs(Math.sin(t * 7 + i * 1.7)) * Math.abs(Math.sin(t * 2.3 + i))})`;
      });
    if (t >= LONG) this.finish();
    return { framed: 0, zoom: 1, look: WHOLE, cursor: last };
  }

  private play(dt: number): View {
    const { replay, framed: f } = this;
    const { length, presses } = replay!.take;
    this.clock += dt;
    if (this.clock > length + HOLD) this.clock = 0;
    const t = Math.min(this.clock, length);
    const due = presses.filter((p) => p.t <= t).length;
    if (due < this.done || t === 0) {
      this.tide.reset();
      this.done = 0;
    }
    for (; this.done < due; this.done++) this.tide.press(presses[this.done].key);
    const hand = replay!.hand(t);
    const path = replay!.path(t);
    const eye = replay!.camera(t);
    return {
      framed: f,
      zoom: eye.zoom,
      look: eye,
      cursor: { x: mix(hand.x, path.x, f), y: mix(hand.y, path.y, f), tilt: path.tilt * f, size: mix(1, 1.6, f) },
      pressed: replay!.pressed(t),
    };
  }

  /** Reads the page before anything on it is changed, so that it is laid out only once for each picture. */
  look(near: boolean): void {
    this.place = near ? boxOf($(this.replay ? "track" : "rec")) : null;
  }

  /** The dot is the record button, and later the playhead. */
  spot = (): Spot => {
    const box = (this.place ??= boxOf($(this.replay ? "track" : "rec")));
    if (this.replay) {
      const t = Math.min(this.clock, this.replay.take.length) / this.replay.take.length;
      return { x: box.x + box.w * t, y: box.y + box.h / 2, r: 9 };
    }
    const beat = this.take ? 1 + 0.12 * Math.sin(this.now() * 7) : 1;
    return { x: box.x + box.w / 2, y: box.y + box.h / 2, r: 13 * beat };
  };
}
