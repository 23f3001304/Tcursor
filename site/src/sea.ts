import { fit, grownAt, opening, OPENING, rest, RIPPLES, sunrise, type Draw, type Pose } from "../../src/shared/brand/sunrise";
import { mix, onFit, page, smooth, touch } from "./maths";

/** Where the sun is, in pixels of the window. */
export interface Spot {
  x: number;
  y: number;
  r: number;
}

/** A spot that may be stretched along its way, as the flying dot is. */
export interface Ball extends Spot {
  turn?: number;
  stretch?: number;
}

export interface Scene {
  sun: Ball | null;
  /** The light of the sun on the sky and the water, from 0 to 1. */
  halo?: number;
  /** 0 is night, 1 is day. */
  dawn: number;
  lift: number[];
  /** Where the water makes room for the sun, in pixels, and how much of it, from 0 to 1. */
  cradle: { x: number; y: number; deep: number };
  splash?: number;
  splashAt?: number;
  ripple?: number;
}

const MOST = 3_800_000;
/** Pixels for each pixel of the page. Waves are soft, and a phone has a small graphics chip behind a very fine screen. */
const DENSE = touch ? 1.5 : 2;
const SLOW = touch ? 0.021 : 0.03;
const SOFTEST = touch ? 0.66 : 0.6;
/** How far a wave can be from its own middle line, and how far the red light of the sun reaches. */
const SWING = 0.4;
const GLOW = 1.8;
const TILT = 0.07;
const START_VIEW = 2.6;

/**
 * The sky and the sea behind the page. The far canvas has the sky and the two far waves, the near
 * one has the sun and the waves in front, so the big letters can stand between them in the water.
 */
export class Sea {
  readonly works: boolean;
  private readonly far: Draw | null;
  private readonly near: Draw | null;
  private sharp = 1;
  private slow = 0;
  private quick = 0;
  private patience = 180;
  private wave = 2;
  private odd = false;
  private lean: [number, number] = [0, 0];
  private leanTo: [number, number] = [0, 0];

  constructor(
    private readonly back: HTMLCanvasElement,
    private readonly front: HTMLCanvasElement,
  ) {
    this.far = sunrise(back, false);
    this.near = this.far && sunrise(front, false);
    this.works = !!this.near;
    this.fitTo();
    onFit(() => this.fitTo());
    addEventListener("pointermove", (e) => {
      if (e.pointerType === "mouse") this.leanTo = [(e.clientX / page.w - 0.5) * 0.12, (0.5 - e.clientY / page.tall) * 0.04];
    });
  }

  private fitTo(): void {
    const full = Math.min(devicePixelRatio, DENSE) ** 2 * page.w * page.tall;
    const scale = Math.min(devicePixelRatio, DENSE) * Math.sqrt(Math.min(1, MOST / full)) * this.sharp;
    for (const canvas of [this.back, this.front]) {
      canvas.width = Math.round(page.w * scale);
      canvas.height = Math.round(page.tall * scale);
    }
  }

  /** A weak graphics card gets a softer picture instead of a stuttering one, and its sharpness back later. */
  private watch(dt: number): void {
    const slow = dt > SLOW;
    this.slow = slow ? this.slow + 1 : Math.max(0, this.slow - 0.25);
    this.quick = slow ? 0 : this.quick + 1;
    if (this.slow > 45 && this.sharp > SOFTEST) this.sharpen(this.sharp * 0.85);
    else if (this.quick > this.patience && this.sharp < 1) {
      this.patience *= 2;
      this.sharpen(Math.min(1, this.sharp / 0.85));
    }
  }

  private sharpen(to: number): void {
    this.slow = this.quick = 0;
    this.sharp = to;
    this.fitTo();
  }

  private move(dt: number): void {
    this.wave += dt * 0.55;
    for (const k of [0, 1] as const) this.lean[k] += (this.leanTo[k] - this.lean[k]) * (1 - Math.exp(-4 * dt));
  }

  private get unit(): number {
    return Math.min(page.w, page.tall) / 2;
  }

  private at(x: number, y: number): [number, number] {
    return [(x - page.w / 2) / this.unit, (page.tall / 2 - y) / this.unit];
  }

  /** An upright screen has more water, so its nearest waves lie lower and stay out of the words. */
  private low(lift: number[]): number[] {
    const more = Math.max(0, Math.min(1.2, page.tall / page.w - 1));
    return lift.map((v, i) => v - more * [0, 0, 0, 0, 0.2, 1][i]);
  }

  /** From where up the far layer shows, and up to where the near one does, in shares of the page. The rest is not drawn. */
  private bands({ rise, sun, sunR, splash }: Pose, [cx, cy, deep]: [number, number, number], halo: number): [number, number] {
    const half = page.tall / this.unit / 2;
    const slope = (Math.tan(TILT) * page.w) / this.unit / 2;
    const tops = rise.map((up, k) => mix(0.72, -0.92, k / 5) + up).filter((_, k) => k > 1);
    const room = deep ? cy + Math.abs(cx) * Math.tan(TILT) : tops[0];
    const low = Math.min(tops[0], room - 0.3) - SWING - slope;
    let high = Math.max(...tops, room + 0.3) + SWING + slope;
    if (sun[1] > -5) high = Math.max(high, sun[1] + sunR * 1.5 + smooth(halo, 0, 0.02) * GLOW);
    if (splash >= 0) high = half;
    return [(low / half + 1) / 2, (high / half + 1) / 2];
  }

  private paint(pose: Pose, { cradle: c, halo = 1 }: Scene, ripple: number, view = 1, whole = false): void {
    const room: [number, number] = [page.w / this.unit / 2 + 0.4, page.tall / this.unit / 2 + 0.4];
    const cradle: [number, number, number] = [...this.at(c.x, c.y), c.deep * pose.grown];
    const look = { time: this.wave, ripple, hit: [pose.sun[0], -0.2] as [number, number], view, room, cradle };
    const more = { ...look, lean: this.lean, halo, glint: 0.35 * halo, shade: whole ? 1 : 0, stars: 0.45 };
    this.back.style.visibility = whole ? "hidden" : "";
    if (whole) return this.near!(pose, { ...more, layers: [0, 5] });
    const [low, high] = this.bands(pose, cradle, halo);
    this.far!(pose, { ...more, layers: [0, 1], band: [low, 1] });
    this.near!(pose, { ...more, layers: [2, 5], band: [0, high] });
  }

  /** `calm` while the page stands still. A phone then draws every second picture, and stays cool. */
  draw(scene: Scene, dt: number, calm = false): void {
    if (!this.works) return;
    this.watch(dt);
    this.move(dt);
    this.odd = touch && calm && !this.odd;
    if (this.odd) return;
    const { sun, dawn, lift, ripple = -1 } = scene;
    const [x, y] = sun ? this.at(sun.x, sun.y) : [0, -9];
    const home = { x, y, r: sun ? sun.r / this.unit : 0 };
    const pose = fit({ ...rest(home), dawn }, { room: [1, 1], corner: 0, view: 1, tilt: TILT, lift: this.low(lift) });
    pose.turn = -(sun?.turn ?? 0);
    pose.stretch = sun?.stretch ?? 0;
    pose.splash = scene.splash ?? -1;
    pose.splashAt = [x, scene.splashAt === undefined ? 0 : this.at(0, scene.splashAt)[1]];
    this.paint(pose, scene, ripple);
  }

  /** The recorder pops up, its dot leaps out, and the pill grows into the page. True when it is over. */
  open(t: number, scene: Scene, dt: number): boolean {
    if (!this.works || !scene.sun) return true;
    this.move(dt);
    const [x, y] = this.at(scene.sun.x, scene.sun.y);
    const grown = grownAt(t);
    const pose = fit(
      opening(t, { x, y, r: scene.sun.r / this.unit }),
      { room: [1, 1], corner: 0, view: 1, tilt: TILT, lift: this.low(scene.lift) },
      grown,
    );
    const rung = RIPPLES.filter((r) => r <= t).pop();
    this.paint(pose, scene, rung === undefined ? -1 : t - rung, START_VIEW + (1 - START_VIEW) * grown, grown < 1);
    return t >= OPENING;
  }
}
