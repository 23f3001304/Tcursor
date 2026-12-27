import { clamp, still, touch } from "./maths";

const PULL = 170;
const DRAG = 15;
const MOST = 26;

const MARKS = `<svg class="point" viewBox="0 0 30 40"><path d="M4 3v27.2l6.5-5.9 4.2 9.9 5.2-2.2-4.2-9.7 9.1-.8Z"/></svg><svg class="slide" viewBox="0 0 44 24"><path d="M13 4 4 12l9 8M31 4l9 8-9 8"/></svg>`;

/** The visitor's pointer, drawn as TCursor would: exactly in its place, leaning as it goes, a ring for every click. */
export class Hand {
  private over: Element | null = null;
  private x = 0;
  private was = 0;
  private lean = 0;
  private turn = 0;

  constructor(private readonly el: HTMLElement) {
    if (touch) return;
    el.innerHTML = MARKS;
    const move = (e: PointerEvent) => {
      if (e.pointerType === "touch") return;
      if (!this.over) this.was = e.clientX;
      this.over = e.target as Element;
      this.x = e.clientX;
      el.style.transform = `translate(${e.clientX}px, ${e.clientY}px)`;
      document.documentElement.classList.add("has-hand");
    };
    addEventListener("pointermove", move, { passive: true });
    addEventListener("pointerdown", (e) => {
      move(e);
      if (e.pointerType === "touch") return;
      el.classList.add("is-down");
      const ring = document.createElement("i");
      ring.onanimationend = () => ring.remove();
      el.prepend(ring);
    });
    for (const end of ["pointerup", "pointercancel"]) addEventListener(end, () => el.classList.remove("is-down"));
    document.documentElement.addEventListener("pointerleave", () => (this.over = null));
  }

  tick(dt: number): void {
    if (touch) return;
    const { classList, style } = this.el;
    // While a take runs the window draws the visitor's pointer itself.
    classList.toggle("is-on", !!this.over && !this.over.closest(".is-taking"));
    if (!this.over || !dt) return;
    classList.toggle("on-link", !!this.over.closest("a, button"));
    classList.toggle("on-tape", !!this.over.closest("#tape"));
    classList.toggle("on-rail", !!this.over.closest("#rail"));
    if (still) return;
    const goal = clamp((this.x - this.was) / dt / 90, -MOST, MOST);
    this.was = this.x;
    this.turn += ((goal - this.lean) * PULL - this.turn * DRAG) * dt;
    this.lean += this.turn * dt;
    style.setProperty("--lean", `${this.lean.toFixed(2)}deg`);
  }
}
