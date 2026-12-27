import { clamp, mix, page, touch, type Box } from "../maths";
import type { Point } from "./take";

export const WIDE = 1334;
export const TALL = 750;
/** How much of the picture the window fills once it stands on the wallpaper, as in the app. */
const FILL = 0.88;
/** Wide shadows are dear on a phone, and there is little room around the window anyway. */
const SOFT = touch ? 0.45 : 1;

const ARROW = `<svg viewBox="0 0 30 40" width="30" height="40"><path d="M4 3v27.2l6.5-5.9 4.2 9.9 5.2-2.2-4.2-9.7 9.1-.8Z" fill="#0c0f16" stroke="#fff" stroke-width="2.4" stroke-linejoin="round"/></svg>`;

export interface View {
  /** 0 is the bare recording, 1 is framed on the wallpaper. */
  framed: number;
  zoom: number;
  look: Point;
  cursor?: Point & { tilt?: number; size?: number; seen?: number };
  /** Seconds since the last click, or -1. */
  pressed?: number;
}

const part = (name: string): HTMLElement => {
  const el = document.createElement("div");
  el.className = name;
  return el;
};

/** A small app in a frame, seen by a camera, with a pointer drawn on top. */
export class Stage {
  readonly over = part("over");
  /** In front of everything, as large as the app and scaled with the window, so its words are laid out only once. */
  readonly front = part("front");
  private readonly wall = part("wall");
  private readonly cam = part("cam");
  private readonly win = part("win");
  private readonly arrow = part("arrow");
  private readonly ring = part("ring");
  private box: Box = { x: 0, y: 0, w: 0, h: 0 };

  constructor(
    readonly host: HTMLElement,
    app: HTMLElement,
  ) {
    this.arrow.innerHTML = ARROW;
    this.win.append(app, this.over, this.ring);
    this.cam.append(this.wall, this.win, this.arrow);
    host.append(this.cam, this.front);
  }

  paper(url: string): void {
    this.wall.style.backgroundImage = `url(${url})`;
  }

  /** Puts the frame on the screen. `seen` from 0 to 1. */
  place(box: Box, radius: number, seen = 1, shadow = 1): void {
    this.box = box;
    const { style } = this.host;
    style.visibility = seen > 0.001 && box.y < page.tall ? "visible" : "hidden";
    style.opacity = `${seen}`;
    style.transform = `translate(${box.x}px, ${box.y}px)`;
    style.width = `${box.w}px`;
    style.height = `${box.h}px`;
    this.front.style.transform = `scale(${box.w / WIDE})`;
    style.borderRadius = `${radius}px`;
    style.boxShadow = `0 ${30 * SOFT}px ${80 * SOFT}px rgba(2, 8, 22, ${0.55 * shadow})`;
  }

  private scale(framed: number): { k: number; x: number; y: number } {
    const { w, h } = this.box;
    const fit = Math.min(w / WIDE, h / TALL);
    const k = mix(Math.max(w / WIDE, h / TALL), fit * FILL, framed);
    return { k, x: (w - WIDE * k) / 2, y: (h - TALL * k) / 2 };
  }

  /** Where a point of the screen is on the bare, unzoomed app. */
  toApp(clientX: number, clientY: number): Point {
    const { k, x, y } = this.scale(0);
    return { x: (clientX - this.box.x - x) / k, y: (clientY - this.box.y - y) / k };
  }

  draw({ framed, zoom, look, cursor, pressed = -1 }: View): void {
    const { w, h } = this.box;
    if (!w || this.host.style.visibility === "hidden") return;
    const { k, x, y } = this.scale(framed);
    const z = mix(1, zoom, framed);
    const pan = (at: number, all: number) => clamp(all / 2 - at * z, all - all * z, 0);
    this.cam.style.transform = `translate(${pan(x + look.x * k, w)}px, ${pan(y + look.y * k, h)}px) scale(${z})`;
    this.win.style.transform = `translate(${x}px, ${y}px) scale(${k})`;
    this.win.style.borderRadius = `${mix(0, 20, framed)}px`;
    this.win.style.boxShadow = framed > 0.01 ? `0 ${40 * framed * SOFT}px ${90 * framed * SOFT}px rgba(4, 12, 30, ${0.45 * framed})` : "none";
    this.arrow.style.opacity = `${cursor ? (cursor.seen ?? 1) : 0}`;
    if (cursor) {
      const dip = pressed >= 0 ? 1 - 0.18 * Math.exp(-(((pressed - 0.06) / 0.07) ** 2)) : 1;
      const size = k * (cursor.size ?? 1) * dip;
      this.arrow.style.transform = `translate(${x + cursor.x * k - 4}px, ${y + cursor.y * k - 3}px) scale(${size}) rotate(${cursor.tilt ?? 0}deg)`;
    }
    const age = pressed / 0.6;
    const rings = cursor && pressed >= 0 && age < 1 ? framed : 0;
    this.ring.style.opacity = `${rings * (1 - age)}`;
    if (rings && cursor) this.ring.style.transform = `translate(${cursor.x}px, ${cursor.y}px) scale(${0.3 + 0.9 * (1 - (1 - age) ** 3)})`;
  }
}
