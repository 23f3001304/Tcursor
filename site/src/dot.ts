import type { Ball, Spot } from "./sea";

const SIZE = 200;

/**
 * The red dot, wherever it is needed. It flies between its jobs and stretches as it goes. Where it is
 * under water the sea draws it, at the place this gives, so there is only ever one dot on one path.
 */
export class Dot {
  private x = 0;
  private y = 0;
  private r = 0;
  private known = false;
  ball: Ball = { x: 0, y: 0, r: 0 };

  constructor(private readonly el: HTMLElement) {}

  /** The next place is taken at once, without a flight to it. */
  forget(): void {
    this.known = false;
    this.show(0);
  }

  /** How much of the dot the page draws, from 0 to 1. */
  show(part: number): void {
    this.el.style.opacity = `${part}`;
    this.el.style.visibility = part > 0 ? "visible" : "hidden";
  }

  /** `loose` from 0, on the spot, to 1, on its way. */
  to(spot: Spot, dt: number, loose: number): void {
    const ease = this.known ? 1 - Math.exp(-(34 - 20 * loose) * dt) : 1;
    const [vx, vy] = [(spot.x - this.x) * ease, (spot.y - this.y) * ease];
    this.x += vx;
    this.y += vy;
    this.r += (spot.r - this.r) * ease;
    const speed = this.known && dt ? Math.hypot(vx, vy) / dt : 0;
    const long = 1 + Math.min(0.35, speed / 5200) * loose;
    const turn = Math.atan2(vy, vx);
    const size = (this.r * 2) / SIZE;
    const flat = `rotate(${turn}rad) scale(${long}, ${1 / long}) rotate(${-turn}rad)`;
    this.el.style.transform = `translate(${this.x}px, ${this.y}px) ${loose > 0 ? flat : ""} scale(${size})`;
    this.ball = { x: this.x, y: this.y, r: this.r, turn, stretch: loose > 0 ? long - 1 : 0 };
    this.known = true;
  }
}
