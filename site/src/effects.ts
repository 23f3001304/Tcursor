import { AT, LOOK, LOOKS } from "./beats";
import type { Demo } from "./demo";
import { $, boxOf, clamp, mix, page, reveal, smooth, still, type Box } from "./maths";
import type { Spot } from "./sea";
import { Stage, TALL, WIDE, type View } from "./stage/Stage";
import type { Tide } from "./stage/tide";

const WALLS = ["day", "aurora", "silk", "dawn", "lake"];
const SPOKEN = "High water is at a quarter to seven so we swim before breakfast".split(" ");
const GAP = 0.024;
const FAINT = 0.004;
/** Where the list at the left of the small app ends. */
const PANEL = 280;

const LIST = [
  ["Spotlight", "Everything but the spot around your pointer goes dark. Six looks, from a plain circle to a soft nebula."],
  ["Blur", "Draw a box around a name, a key or an address. It stays hidden in the export too."],
  ["Camera", "Your webcam in any corner, round or square. It can move, grow and change its shape while you talk."],
  ["Captions", "Written on your own graphics card from what you say. Fix a word, and it is fixed in the video."],
  ["Backgrounds", "Fifty-three wallpapers, plain colours, gradients, or a picture of your own."],
  ["Any shape", "Wide, square, classic or upright, from the same recording. The camera follows your pointer in each."],
];
const [SPOT, BLUR, CAMERA, CAPTIONS, BACKGROUNDS, SHAPES] = [0, 1, 2, 3, 4, 5];

const SEATS = [
  { left: "72%", top: "50%", width: "21%", borderRadius: "50%" },
  { left: "5%", top: "46%", width: "24%", borderRadius: "18%" },
  { left: "57%", top: "10%", width: "37%", borderRadius: "9%" },
];
const FACE = `<svg viewBox="0 0 200 200"><defs><linearGradient id="room" x2="0" y2="1"><stop stop-color="#ffd3a1"/><stop offset="1" stop-color="#f08a5b"/></linearGradient></defs><rect width="200" height="200" fill="url(#room)"/><path d="M18 212c4-52 40-70 82-70s78 18 82 70Z" fill="#15507a"/><path d="M80 118h40v32c-10 14-30 14-40 0Z" fill="#a9653f"/><ellipse cx="100" cy="88" rx="35" ry="42" fill="#c57f53"/><path d="M62 92c-8-46 16-64 42-62 30 2 42 26 34 62-4-18-12-28-20-32-18 8-40 8-48 4-4 8-6 16-8 28Z" fill="#23150f"/></svg>`;

const add = (host: HTMLElement, name: string): HTMLElement => {
  const el = document.createElement("div");
  el.className = `fx ${name}`;
  host.append(el);
  return el;
};

/** Where a narrow frame looks: at the list, the start of the page or its end. Never at half a panel. */
const framing = (at: number, half: number): number => {
  const end = WIDE - half + 60;
  if (at < PANEL + 50) return half - 60;
  return at < 880 ? Math.min(PANEL + half - 16, end) : end;
};

/** The list of effects, and what each of them does to the live window. */
export class Effects {
  private readonly words: HTMLElement[];
  private readonly buttons: HTMLButtonElement[];
  private readonly part: Record<"spot" | "blur" | "me" | "cap", HTMLElement>;
  private readonly there = { spot: 0, blur: 0, me: 0, cap: 0, near: 0, shapes: 0 };
  private readonly frames: Stage[];
  private readonly pans: number[] = [];
  /** Kept, so that every wallpaper is ready before it is shown. */
  private readonly walls: HTMLImageElement[] = [];
  private readied = 0;
  private index = -1;
  private since = 0;
  private wall = "";
  private word: Box | null = null;

  constructor(
    private readonly stage: Stage,
    others: Tide[],
    go: (at: number) => void,
  ) {
    this.part = { spot: add(stage.over, "spot"), blur: add(stage.over, "blur"), me: add(stage.front, "me"), cap: add(stage.front, "cap") };
    this.part.me.innerHTML = FACE;
    this.frames = others.map((tide) => {
      const host = document.createElement("div");
      host.className = "stage";
      host.inert = true;
      stage.host.after(host);
      return new Stage(host, tide.el);
    });
    this.words = LIST.map(([name], i) => {
      const li = document.createElement("li");
      const button = document.createElement("button");
      button.textContent = name;
      button.onclick = () => go(AT.looks + i * LOOK);
      li.append(button);
      $("fx-list").append(li);
      return li;
    });
    this.buttons = this.words.map((li) => li.firstElementChild as HTMLButtonElement);
    this.paper("day");
    for (const [i, name] of WALLS.entries()) {
      this.walls[i] = new Image();
      this.walls[i].src = `./walls/${name}.webp`;
      this.walls[i].decode().catch(() => {});
    }
  }

  private paper(name: string): void {
    if (name === this.wall) return;
    this.wall = name;
    for (const stage of [this.stage, ...this.frames]) stage.paper(`./walls/${name}.webp`);
  }

  private pick(index: number): void {
    if (index === this.index) return;
    this.index = index;
    this.since = 0;
    this.buttons.forEach((b, i) => b.setAttribute("aria-current", `${i === index}`));
    if (index !== BACKGROUNDS) this.paper("day");
    if (index < 0) return;
    $("fx-words").textContent = LIST[index][1];
    if (!still) $("fx-words").animate([{ opacity: 0, translate: "0 10px" }, {}], { duration: 420, easing: "cubic-bezier(.2,.8,.2,1)" });
  }

  /** Four frames that fill the place of the one: wide, square, classic and upright. */
  private cells({ x, y, w, h }: Box): Box[] {
    const gap = GAP * w;
    const wide = (w - 1.32143 * gap) / 1.55748;
    const small = (wide - gap) / (7 / 3);
    const all = wide * 0.5625 + gap + small;
    const top = y + h - all;
    const low = top + wide * 0.5625 + gap;
    return [
      { x, y: top, w: wide, h: wide * 0.5625 },
      { x, y: low, w: small, h: small },
      { x: x + small + gap, y: low, w: (small * 4) / 3, h: small },
      { x: x + wide + gap, y: top, w: all * 0.5625, h: all },
    ];
  }

  /** The frame of the window, once "Any shape" has made room for the others. */
  frame(slot: Box): Box {
    const [cell] = this.cells(slot);
    const t = this.there.shapes;
    return { x: mix(slot.x, cell.x, t), y: mix(slot.y, cell.y, t), w: mix(slot.w, cell.w, t), h: mix(slot.h, cell.h, t) };
  }

  /** Lays the effect of this moment over `view`. `slot` is where the frames go, with any drop. */
  draw(u: number, dt: number, demo: Demo, view: View, slot: Box): View {
    const inEditor = u < AT.looks - 0.35;
    this.pick(inEditor ? -1 : clamp(Math.round((u - AT.looks) / LOOK), 0, LOOKS - 1));
    this.since += dt;
    const t = still ? 3 : this.since;
    const tracks = demo.tracks();
    const is = (k: number) => (this.index === k ? 1 : 0);
    const want = {
      spot: inEditor ? tracks.spot : is(SPOT),
      blur: inEditor ? tracks.blur : is(BLUR) && t % 5 > 0.9 && t % 5 < 4.6 ? 1 : 0,
      me: is(CAMERA),
      cap: inEditor ? (tracks.words.length ? 1 : 0) : is(CAPTIONS),
      near: is(BLUR),
      shapes: is(SHAPES),
    };
    for (const k of Object.keys(want) as (keyof typeof want)[]) this.there[k] += (want[k] - this.there[k]) * (1 - Math.exp(-7 * dt));
    if (u < AT.try + 0.12) Object.assign(this.there, { spot: 0, blur: 0, cap: 0 });

    const { spot, blur, me, cap } = this.part;
    const at = view.cursor ?? { x: WIDE / 2, y: TALL / 2 };
    spot.style.opacity = `${this.there.spot}`;
    if (this.there.spot > 0.01)
      spot.style.background = `radial-gradient(circle 250px at ${at.x}px ${at.y}px, transparent 58%, rgba(6, 14, 32, 0.76) 100%)`;
    blur.style.opacity = this.there.blur > 0.02 ? "1" : "0";
    blur.style.backdropFilter = `blur(${10 * this.there.blur}px)`;
    blur.style.clipPath = `inset(0 ${(1 - this.there.blur) * 100}% 0 0 round 14px)`;
    me.style.opacity = `${this.there.me}`;
    if (this.there.me > 0.01) Object.assign(me.style, SEATS[Math.floor(t / 1.9) % 3]);
    cap.style.opacity = `${this.there.cap}`;
    this.caption(inEditor ? tracks.words : SPOKEN, inEditor ? tracks.now : Math.floor((t * 2.6) % (SPOKEN.length + 3)));
    if (is(BACKGROUNDS)) this.paper(WALLS[(1 + Math.floor(t / 1.6)) % WALLS.length]);
    this.list(u);
    this.others(view, slot, dt);

    const calm = smooth(u, AT.say + 0.2, AT.looks - 0.4);
    const close = this.there.near;
    return {
      ...view,
      zoom: mix(mix(view.zoom, 1, calm), 1.8, close),
      look: { x: mix(view.look.x, 300, close), y: mix(view.look.y, 600, close) },
    };
  }

  hide(): void {
    for (const stage of this.frames) stage.place({ x: 0, y: page.tall * 2, w: 1, h: 1 }, 0, 0);
    for (const li of this.words) reveal(li, 0);
    reveal($("fx-words"), 0);
  }

  private caption(words: string[], now: number): void {
    if (!words.length || this.there.cap < 0.01) return;
    const line = words.length > 8 ? Math.floor(Math.min(now, words.length - 1) / 6) : 0;
    const shown = words.length > 8 ? words.slice(line * 6, line * 6 + 6) : words;
    const html = shown.map((w, i) => `<span class="${line * 6 + i === now ? "now" : ""}">${w}</span>`).join(" ");
    if (this.part.cap.innerHTML !== html) this.part.cap.innerHTML = html;
  }

  private list(u: number): void {
    const last = AT.looks + (LOOKS - 1) * LOOK;
    this.words.forEach((li, i) => {
      const into = smooth(u, AT.looks - 0.42 + i * 0.03, AT.looks - 0.16 + i * 0.03);
      const out = smooth(u, last + 0.12 + i * 0.04, last + 0.45 + i * 0.04);
      reveal(li, into * (1 - out), (1 - into) * 70 - out * 70);
    });
    const p = $("fx-words");
    reveal(p, smooth(u, AT.looks - 0.4, AT.looks - 0.05) * (1 - smooth(u, last + 0.12, last + 0.4)));
  }

  private others(view: View, slot: Box, dt: number): void {
    const cells = this.cells(slot);
    if (this.index >= SPOT) this.readied++;
    this.frames.forEach((stage, i) => {
      const shown = smooth(this.there.shapes, 0.25 + i * 0.12, 0.7 + i * 0.12);
      // Each is drawn once beforehand, too faint to see, so that they do not all start in the same frame.
      const t = this.index >= SPOT && this.readied === i * 8 ? Math.max(FAINT, shown) : shown;
      const cell = cells[i + 1];
      const small = mix(0.82, 1, t);
      stage.place(
        { x: cell.x + (cell.w * (1 - small)) / 2, y: cell.y + (cell.h * (1 - small)) / 2, w: cell.w * small, h: cell.h * small },
        18,
        t,
      );
      if (t < 0.001) return;
      const k = Math.min(cell.w / WIDE, cell.h / TALL) * 0.88;
      const zoom = Math.max(1, (cell.h * 0.84) / (TALL * k));
      const half = cell.w / 2 / (k * zoom);
      const goal = half * 2 > WIDE ? WIDE / 2 : framing(view.cursor?.x ?? 0, half);
      this.pans[i] = mix(this.pans[i] ?? goal, goal, 1 - Math.exp(-5 * dt));
      stage.draw({ ...view, zoom, look: { x: this.pans[i], y: TALL / 2 } });
    });
  }

  /** Reads the page before anything on it is changed, so that it is laid out only once for each picture. */
  look(near: boolean): void {
    this.word = near ? boxOf(this.buttons[Math.max(0, this.index)]) : null;
  }

  /** The dot stands in front of the word that is picked. */
  spot = (): Spot => {
    const { x, y, h } = (this.word ??= boxOf(this.buttons[Math.max(0, this.index)]));
    const r = clamp(h * 0.17, 6, 14);
    return { x: x - r * 1.9, y: y + h * 0.56, r };
  };
}
