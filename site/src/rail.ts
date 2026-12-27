import { LAST } from "./beats";
import type { Glide } from "./glide";
import { $, clamp, still } from "./maths";

const PAD = 14;
const MIDDLE = 14;
const LEAST = 56;
const STEP = 6;
const SWELL = 8;
/** Screens a second that make the highest waves. */
const FAST = 2.2;
const WAVE = 13;
const REACH = 120;

/** The scroll bar: a line of water at the side. It ripples as the page moves and lies still when the page does. */
export class Rail {
  private readonly line: SVGPathElement;
  private readonly thumb: SVGPathElement;
  private grab = -1;
  private was = 0;
  private loud = 0;
  private turn = 0;
  private drawn = "";

  constructor(glide: Glide) {
    const el = $("rail");
    el.innerHTML = `<svg><path class="line"/><path class="thumb"/></svg>`;
    [this.line, this.thumb] = el.querySelectorAll("path");
    el.addEventListener("pointerdown", (e) => {
      if (e.button) return;
      e.preventDefault();
      el.setPointerCapture(e.pointerId);
      el.classList.add("is-held");
      const { top, size } = this.place(glide.at);
      const on = e.clientY >= top && e.clientY <= top + size;
      this.grab = on ? e.clientY - top : size / 2;
      if (!on) glide.to(this.film(e.clientY));
    });
    el.addEventListener("pointermove", (e) => {
      if (this.grab >= 0 && e.movementY) glide.to(this.film(e.clientY), true);
    });
    const end = () => {
      this.grab = -1;
      el.classList.remove("is-held");
    };
    for (const over of ["pointerup", "pointercancel"]) el.addEventListener(over, end);
  }

  private place(u: number): { top: number; size: number; way: number } {
    const all = innerHeight - PAD * 2;
    const size = Math.max(LEAST, (all * innerHeight) / document.documentElement.scrollHeight);
    const way = all - size;
    return { top: PAD + (way * u) / LAST, size, way };
  }

  private film(y: number): number {
    return clamp((y - this.grab - PAD) / this.place(0).way) * LAST;
  }

  private wave(from: number, to: number, mid: number): string {
    const x = (y: number) => {
      const far = (y - mid) / REACH;
      return MIDDLE + this.loud * SWELL * Math.exp(-far * far) * Math.sin(y / WAVE - this.turn);
    };
    const steps = Math.max(1, Math.ceil((to - from) / STEP));
    const at = (i: number) => from + ((to - from) * i) / steps;
    return `M${Array.from({ length: steps + 1 }, (_, i) => `${x(at(i)).toFixed(2)} ${at(i).toFixed(1)}`).join("L")}`;
  }

  show(u: number, dt: number): void {
    const by = u - this.was;
    this.was = u;
    if (!still && dt > 0) {
      const goal = clamp(Math.abs(by) / dt / FAST);
      this.loud += (goal - this.loud) * (1 - Math.exp(-dt * (goal > this.loud ? 9 : 3)));
      if (this.loud < 0.004) this.loud = 0;
      this.turn += by * 5 + dt * 5;
    }
    const { top, size } = this.place(u);
    const now = this.loud ? "" : `${top.toFixed(1)} ${size.toFixed(1)} ${innerHeight}`;
    if (now && now === this.drawn) return;
    this.drawn = now;
    const mid = top + size / 2;
    this.line.setAttribute("d", this.wave(PAD, innerHeight - PAD, mid));
    this.thumb.setAttribute("d", this.wave(top + 4, top + size - 4, mid));
  }
}
