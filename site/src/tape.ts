import { ACTS, LAST } from "./beats";
import type { Glide } from "./glide";
import { $, clamp, onFit } from "./maths";

/** The scroll bar as a timeline: one block for each part of the page, and a playhead to drag. */
export class Tape {
  private readonly blocks: HTMLAnchorElement[];
  private readonly head = document.createElement("i");
  private places: [number, number][] = [];
  private current = -1;

  constructor(private readonly glide: Glide) {
    const tape = $("tape");
    this.blocks = ACTS.map((act, i) => {
      const a = document.createElement("a");
      a.href = `#${act.id}`;
      a.textContent = act.name;
      a.draggable = false;
      a.style.setProperty("--w", `${Math.max(LAST / 11, (ACTS[i + 1]?.from ?? LAST) - act.from)}`);
      tape.append(a);
      return a;
    });
    tape.append(this.head);
    onFit(() => (this.places = []));
    let from = -1;
    let dragged = false;
    tape.addEventListener("pointerdown", (e) => {
      from = e.clientX;
      dragged = false;
      tape.setPointerCapture(e.pointerId);
    });
    tape.addEventListener("pointermove", (e) => {
      if (from < 0 || (!dragged && Math.abs(e.clientX - from) < 5)) return;
      dragged = true;
      glide.to(this.film(e.clientX), true);
    });
    const end = () => (from = -1);
    tape.addEventListener("pointerup", (e) => {
      if (from >= 0 && !dragged) this.go(this.under(e.clientX));
      end();
    });
    tape.addEventListener("pointercancel", end);
    tape.addEventListener("click", (e) => {
      e.preventDefault();
      if (!e.detail) this.go(this.blocks.indexOf((e.target as HTMLElement).closest("a")!));
    });
  }

  private go(i: number): void {
    if (ACTS[i]) this.glide.to(ACTS[i].to);
  }

  private under(x: number): number {
    return Math.max(
      0,
      this.blocks.findLastIndex((b) => b.getBoundingClientRect().left <= x),
    );
  }

  private film(x: number): number {
    const i = this.under(x);
    const box = this.blocks[i].getBoundingClientRect();
    return ACTS[i].from + clamp((x - box.left) / box.width) * ((ACTS[i + 1]?.from ?? LAST) - ACTS[i].from);
  }

  show(u: number): void {
    const i = Math.max(
      0,
      ACTS.findLastIndex((act) => act.from <= u + 0.01),
    );
    if (!this.places.length) this.places = this.blocks.map((b) => [b.offsetLeft, b.offsetWidth]);
    const [left, wide] = this.places[i];
    const share = clamp((u - ACTS[i].from) / ((ACTS[i + 1]?.from ?? LAST) - ACTS[i].from));
    this.head.style.transform = `translateX(${left + wide * share}px)`;
    if (i === this.current) return;
    this.current = i;
    this.blocks.forEach((el, k) => el.setAttribute("aria-current", `${k === i}`));
  }
}
