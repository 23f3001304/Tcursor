import { LAST, STOPS } from "./beats";
import { $, clamp, page, still, touch } from "./maths";

/** How much scroll one screen of the film takes. More is slower. */
export const LONG = 0.95;
/** The page follows the wheel on a soft spring that never swings over. */
const PULL = 36;
const DRAG = 2 * Math.sqrt(PULL);
const NOTCH = 160;
/** Stopping this close before a scene, in screens, lets the page roll on to it. It never rolls back. */
const NEAR = 0.17;
const REST = 0.2;
const SETTLE_SPEED = 0.45;
const WHEEL_SPEED = 3;
/** How closely the page follows a finger. Scrolling on a phone comes in uneven steps, and this rounds them off. */
const FINGER = 26;

/** Smooth scrolling. It goes as far as the hand does. A touch screen scrolls by itself, on marks set here. */
export class Glide {
  /** Where the page is, in screens. */
  at = 0;
  private unit = 1;
  private goal = 0;
  private lead = 0;
  private speed = 0;
  private pace = WHEEL_SPEED;
  private idle = 0;
  private way = 1;
  private put = -1;
  private moving = false;
  private landed = true;
  private readonly marks = touch && !still ? STOPS.map(() => $("film").appendChild(document.createElement("i"))) : [];

  constructor() {
    this.measure();
    addEventListener("scroll", () => this.follow(), { passive: true });
    if (this.marks.length) document.documentElement.classList.add("touch");
    if (still) return;
    if (touch) addEventListener("touchstart", () => this.halt(), { passive: true });
    addEventListener("wheel", (e) => this.wheel(e), { passive: false });
    addEventListener("keydown", (e) => this.key(e));
  }

  measure(): void {
    this.unit = Math.max(1, (document.documentElement.scrollHeight - page.tall) / LAST);
    this.marks.forEach((mark, i) => (mark.style.top = `${STOPS[i] * this.unit}px`));
    this.put = -1;
    this.follow();
    this.at = this.goal;
  }

  /** Goes to a place on the film. */
  to(at: number, now = false): void {
    if (still || now) {
      scrollTo({ top: at * this.unit, behavior: "instant" });
      this.halt();
      this.follow();
      this.at = this.goal;
      return;
    }
    this.snap(false);
    this.goal = at;
    this.pace = clamp(Math.abs(at - this.at) / 1.5, 0.8, 5);
    this.landed = this.moving = true;
  }

  /** The browser's own snapping would pull at every step that the page takes by itself. */
  private snap(on: boolean): void {
    if (this.marks.length) document.documentElement.style.scrollSnapType = on ? "" : "none";
  }

  private halt(): void {
    if (this.moving) this.snap(true);
    this.moving = false;
  }

  tick(dt: number): void {
    if (!this.moving) {
      if (Math.abs(this.goal - this.at) < 0.0002) this.at = this.goal;
      else this.at += (this.goal - this.at) * (1 - Math.exp(-FINGER * dt));
      return;
    }
    this.idle += dt;
    if (!this.landed && this.idle > REST) this.settle();
    const most = this.pace * dt;
    this.lead += clamp(this.goal - this.lead, -most, most);
    this.speed += ((this.lead - this.at) * PULL - this.speed * DRAG) * dt;
    this.at = clamp(this.at + this.speed * dt, 0, LAST);
    if (this.landed && Math.abs(this.goal - this.at) < 0.0004 && Math.abs(this.speed) < 0.002) {
      this.at = this.goal;
      this.halt();
    }
    this.put = this.at * this.unit;
    scrollTo({ top: this.put, behavior: "instant" });
  }

  private follow(): void {
    if (this.put >= 0 && Math.abs(scrollY - this.put) < 2) return;
    this.goal = this.lead = clamp(scrollY / this.unit, 0, LAST);
    if (!touch) this.at = this.goal;
    this.speed = 0;
    this.halt();
    this.put = -1;
  }

  private wheel(e: WheelEvent): void {
    if (e.ctrlKey) return;
    e.preventDefault();
    const size = e.deltaMode === 1 ? 32 : e.deltaMode === 2 ? innerHeight : 1;
    const by = clamp(e.deltaY * size, -NOTCH, NOTCH);
    if (!by) return;
    if (this.landed) this.goal = this.lead = this.at;
    this.goal = clamp(this.goal + by / this.unit, 0, LAST);
    this.pace = WHEEL_SPEED;
    this.way = Math.sign(by);
    this.idle = 0;
    this.landed = false;
    this.moving = true;
  }

  private settle(): void {
    this.landed = true;
    const near = STOPS.find((s) => (s - this.goal) * this.way >= 0 && Math.abs(s - this.goal) < NEAR);
    if (near === undefined) return;
    this.goal = near;
    this.pace = SETTLE_SPEED;
  }

  private key(e: KeyboardEvent): void {
    const busy = (e.target as HTMLElement).closest("a, button");
    if (e.altKey || e.ctrlKey || e.metaKey || (busy && (e.key === " " || e.key === "Enter"))) return;
    const back = e.key === "ArrowUp" || e.key === "PageUp" || (e.key === " " && e.shiftKey);
    const on = e.key === "ArrowDown" || e.key === "PageDown" || (e.key === " " && !e.shiftKey);
    let to: number | undefined;
    if (on) to = STOPS.find((s) => s > this.goal + 0.01);
    if (back) to = STOPS.findLast((s) => s < this.goal - 0.01);
    if (e.key === "Home") to = 0;
    if (e.key === "End") to = LAST;
    if (!on && !back && to === undefined) return;
    e.preventDefault();
    if (to !== undefined) this.to(to);
  }
}
