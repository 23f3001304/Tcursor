import { fit, grownAt, opening, OPENING, rest, RIPPLES, sunrise, type Draw, type Pose } from "../../src/shared/brand/sunrise";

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
  private lean: [number, number] = [0, 0];
  private leanTo: [number, number] = [0, 0];

  constructor(
    private readonly back: HTMLCanvasElement,
    private readonly front: HTMLCanvasElement,
  ) {
    this.far = sunrise(back);
    this.near = this.far && sunrise(front);
    this.works = !!this.near;
    this.fitTo();
    addEventListener("resize", () => this.fitTo());
    addEventListener("pointermove", (e) => {
      if (e.pointerType === "mouse") this.leanTo = [(e.clientX / innerWidth - 0.5) * 0.12, (0.5 - e.clientY / innerHeight) * 0.04];
    });
  }

  private fitTo(): void {
    const full = Math.min(devicePixelRatio, 2) ** 2 * innerWidth * innerHeight;
    const scale = Math.min(devicePixelRatio, 2) * Math.sqrt(Math.min(1, MOST / full)) * this.sharp;
    for (const canvas of [this.back, this.front]) {
      canvas.width = Math.round(innerWidth * scale);
      canvas.height = Math.round(innerHeight * scale);
    }
  }

  /** A weak graphics card gets a softer picture instead of a stuttering one, and its sharpness back later. */
  private watch(dt: number): void {
    const slow = dt > 0.03;
    this.slow = slow ? this.slow + 1 : Math.max(0, this.slow - 0.25);
    this.quick = slow ? 0 : this.quick + 1;
    if (this.slow > 45 && this.sharp > 0.6) this.sharpen(this.sharp * 0.85);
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
    return Math.min(innerWidth, innerHeight) / 2;
  }

  private at(x: number, y: number): [number, number] {
    return [(x - innerWidth / 2) / this.unit, (innerHeight / 2 - y) / this.unit];
  }

  /** An upright screen has more water, so its nearest waves lie lower and stay out of the words. */
  private low(lift: number[]): number[] {
    const more = Math.max(0, Math.min(1.2, innerHeight / innerWidth - 1));
    return lift.map((v, i) => v - more * [0, 0, 0, 0, 0.2, 1][i]);
  }

  private paint(pose: Pose, { cradle: c, halo = 1 }: Scene, ripple: number, view = 1, whole = false): void {
    const room: [number, number] = [innerWidth / this.unit / 2 + 0.4, innerHeight / this.unit / 2 + 0.4];
    const cradle: [number, number, number] = [...this.at(c.x, c.y), c.deep * pose.grown];
    const look = { time: this.wave, ripple, hit: [pose.sun[0], -0.2] as [number, number], view, room, cradle };
    const more = { ...look, lean: this.lean, halo, glint: 0.35 * halo, shade: whole ? 1 : 0, stars: 0.45 };
    this.back.style.visibility = whole ? "hidden" : "";
    if (!whole) this.far!(pose, { ...more, layers: [0, 1] });
    this.near!(pose, { ...more, layers: whole ? [0, 5] : [2, 5] });
  }

  draw(scene: Scene, dt: number): void {
    if (!this.works) return;
    this.watch(dt);
    this.move(dt);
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
