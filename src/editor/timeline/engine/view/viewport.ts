import { LEAD, RULER } from "../../model/tracks";

export const TAIL = 16;
const EASE_X = 20;
const EASE_Y = 22;
const FLING_STOP = 5.5;
const CLOSEST = 0.3;

const clamp = (v: number, lo: number, hi: number) => Math.max(lo, Math.min(hi, v));

export class Viewport {
  w = 100;
  h = 100;
  dur = 1;
  at = 0;
  scale = 0.01;
  toAt = 0;
  toScale = 0.01;
  y = 0;
  toY = 0;
  bottom = 0;
  private fling = { x: 0, y: 0 };

  get least(): number {
    return Math.max(1e-6, (this.w - TAIL - LEAD) / this.dur);
  }
  get most(): number {
    return Math.max(CLOSEST, this.least * 6);
  }
  get whole(): boolean {
    return this.toScale <= this.least * 1.001;
  }
  get share(): number {
    return clamp(Math.log(this.toScale / this.least) / Math.log(this.most / this.least), 0, 1);
  }
  get still(): boolean {
    return this.whole && this.bottom <= 0;
  }
  get room(): number {
    return this.h - RULER;
  }
  x(t: number): number {
    return (t - this.at) * this.scale;
  }
  t(x: number): number {
    return this.at + x / this.scale;
  }
  time(x: number): number {
    return clamp(this.t(x), 0, this.dur);
  }

  private limit(at: number, scale: number): number {
    return Math.max(-LEAD / scale, Math.min(this.dur + TAIL / scale - this.w / scale, at));
  }

  resize(w: number, h: number, dur: number): void {
    const whole = this.whole || this.dur !== dur;
    this.w = w;
    this.h = h;
    this.dur = dur;
    if (whole) {
      this.scale = this.toScale = this.least;
      this.at = this.toAt = -LEAD / this.least;
    } else {
      this.toScale = clamp(this.toScale, this.least, this.most);
      this.toAt = this.limit(this.toAt, this.toScale);
    }
    this.clampY();
  }

  zoomTo(scale: number, t: number, px = (t - this.toAt) * this.toScale): void {
    const hold = px < 0 || px > this.w ? this.w / 2 : px;
    this.toScale = clamp(scale, this.least, this.most);
    this.toAt = this.limit(t - hold / this.toScale, this.toScale);
  }
  zoomToShare(share: number, t: number): void {
    this.zoomTo(this.least * (this.most / this.least) ** clamp(share, 0, 1), t);
  }
  reveal(s: number, e: number, share: number): void {
    this.zoomTo((this.w * share) / Math.max(1, e - s), (s + e) / 2, this.w / 2);
  }
  bringIn(t: number): void {
    const x = (t - this.toAt) * this.toScale;
    if (x < 24 || x > this.w - 24) this.toAt = this.limit(t - this.w / 2 / this.toScale, this.toScale);
  }
  scrollTo(at: number): void {
    this.at = this.toAt = this.limit(at, this.toScale);
  }
  slideBy(px: number): void {
    this.toAt = this.limit(this.toAt + px / this.toScale, this.toScale);
  }
  rollTo(y: number): void {
    this.y = this.toY = y;
    this.clampY();
  }
  rollIn(y: number, h: number): void {
    this.toY = Math.min(y, Math.max(this.toY, y + h - this.room));
    this.clampY();
  }
  clampY(): void {
    this.y = clamp(this.y, 0, this.bottom);
    this.toY = clamp(this.toY, 0, this.bottom);
  }

  hold(): void {
    this.fling = { x: 0, y: 0 };
    this.toAt = this.at;
    this.toY = this.y;
  }
  throwBy(vx: number, vy: number): void {
    this.fling = { x: vx, y: vy };
  }

  step(dt: number): { moved: boolean; view: boolean } {
    let moved = false;
    let view = false;
    const v = this.fling;
    if (Math.abs(v.x) + Math.abs(v.y) > 12) {
      const k = Math.exp(-FLING_STOP * dt);
      this.at = this.toAt = this.limit(this.at + (v.x * dt) / this.toScale, this.toScale);
      this.rollTo(this.y + v.y * dt);
      v.x *= k;
      v.y *= k;
      moved = view = true;
    } else if (this.y !== this.toY) {
      const left = this.toY - this.y;
      this.y = Math.abs(left) < 0.3 ? this.toY : this.y + left * (1 - Math.exp(-EASE_Y * dt));
      moved = true;
    }
    if (this.at !== this.toAt || this.scale !== this.toScale) {
      const f = 1 - Math.exp(-EASE_X * dt);
      const ratio = this.toScale / this.scale;
      this.scale = Math.abs(Math.log(ratio)) < 0.001 ? this.toScale : this.scale * ratio ** f;
      const left = this.toAt - this.at;
      this.at = Math.abs(left) * this.scale < 0.2 ? this.toAt : this.at + left * f;
      moved = true;
    }
    return { moved, view };
  }

  follow(t: number): boolean {
    if (this.toScale <= this.least * 1.05 || (t - this.toAt) * this.toScale <= this.w * 0.92) return false;
    this.toAt = this.limit(t - (this.w * 0.08) / this.toScale, this.toScale);
    return true;
  }
}
