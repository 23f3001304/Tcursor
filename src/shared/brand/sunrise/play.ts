import { sunrise } from "./draw";
import { glide, type Glide } from "./glide";
import {
  HOP,
  hop,
  opening,
  OPENING,
  progress,
  rest,
  RIPPLES,
  type Home,
  type Point,
  type Pose,
} from "./poses";

export type Scene = "opening" | "idle" | "recording" | "progress";

export interface Frame {
  room: Point;
  corner: number;
  view: number;
  tilt: number;
  lift: number[];
  trough?: number;
}

export interface Setting {
  view?: number;
  still?: boolean;
  home?: Home;
  opensTo?: "idle" | "progress";
  frame?: Frame;
  glint?: number;
}

export interface Player {
  show(scene: Scene, done?: number): void;
  hop(): void;
  nudge(): void;
  lean(to: Point): void;
  leave(): Promise<void>;
  stop(): void;
}

const GROWS = [1.45, 2.15];
const RIPPLE_LASTS = 4;
const LANDS = 0.62;
const NUDGE = 2.2;
const LEAVES = { from: 3, to: 0.2, takes: 1.5 };
const FRAME_MS = 15;

export function grownAt(t: number): number {
  const x = Math.max(0, Math.min(1, (t - GROWS[0]) / (GROWS[1] - GROWS[0])));
  return x * x * (3 - 2 * x);
}

export function fit(pose: Pose, frame: Frame | undefined, grown = 1): Pose {
  if (!frame) return pose;
  const calm = (v: number) => 1 + (v - 1) * (1 - grown);
  return {
    ...pose,
    grown,
    loose: 1,
    tilt: frame.tilt,
    jelly: [calm(pose.jelly[0]), calm(pose.jelly[1])],
    rise: pose.rise.map((v, k) => v + frame.lift[k]),
  };
}

export function play(canvas: HTMLCanvasElement, setting: Setting = {}): Player | null {
  const { view = 1.5, still = false, home, opensTo = "idle", frame, glint = 0 } = setting;
  const draw = sunrise(canvas);
  if (!draw) return null;
  const goal = (scene: Scene, done: number): Pose =>
    scene === "progress" ? progress(done, home) : rest(home);
  const first = goal(opensTo, 0);
  const opened: Home = { x: first.sun[0], y: first.sun[1], r: first.sunR };

  let scene: Scene | null = null;
  let share = 1;
  let sun: Glide | null = null;
  let since = 0;
  let hopped = -Infinity;
  let nudged = -Infinity;
  let left: { at: number; over: () => void } | null = null;
  let leans: Point = [0, 0];
  const leaning: Point = [0, 0];
  let wave = 2;
  let energy = 0;
  let last = performance.now();
  let loop = 0;

  const paint = (pose: Pose, grown: number, ripple: number) => {
    const wide = frame ? view + (frame.view - view) * grown : view;
    const seen = fit(pose, frame, grown);
    const cradle: [number, number, number] = [
      seen.sun[0],
      frame?.trough ?? 0,
      frame?.trough === undefined ? 0 : grown,
    ];
    const more = frame && { room: frame.room, corner: frame.corner, cradle };
    draw(seen, {
      time: wave,
      energy,
      ripple,
      hit: [seen.sun[0], -0.2],
      view: wide,
      glint,
      lean: leaning,
      ...more,
    });
  };

  const tick = (now: number) => {
    loop = requestAnimationFrame(tick);
    if (now - last < FRAME_MS || !scene) return;
    const dt = Math.min(0.05, (now - last) / 1000);
    last = now;
    energy += ((scene === "recording" ? 1 : 0) - energy) * Math.min(1, dt * 4);
    wave += dt * (0.55 + energy * 0.9);
    for (const k of [0, 1]) leaning[k] += (leans[k] - leaning[k]) * (1 - Math.exp(-5 * dt));
    if (left) {
      const p = Math.min(1, (now - left.at) / 1000 / LEAVES.takes);
      const back = LEAVES.from + (LEAVES.to - LEAVES.from) * p;
      paint(opening(back, home), grownAt(back), -1);
      if (p >= 1) left.over();
      return;
    }
    const t = (now - since) / 1000;
    if (scene === "opening") {
      const pose = opening(t, opened, first.dawn);
      const rung = RIPPLES.filter((r) => r <= t).pop();
      sun = glide(pose);
      paint(pose, grownAt(t), rung === undefined ? -1 : t - rung);
      if (t >= OPENING) [scene, share] = [opensTo, 0];
      return;
    }
    const aim = goal(scene, share);
    sun ??= glide(aim);
    sun.follow(aim, dt);
    const inHop = (now - hopped) / 1000;
    const age = Math.min(inHop - LANDS, (now - nudged) / 1000);
    paint(inHop < HOP ? hop(inHop, home) : sun.pose(aim), 1, age >= 0 && age < RIPPLE_LASTS ? age : -1);
  };
  if (!still) loop = requestAnimationFrame(tick);

  return {
    show(next, done = 1) {
      share = done;
      if (scene !== next) since = performance.now();
      scene = next;
      if (still) paint(next === "opening" ? first : goal(next, done), 1, -1);
    },
    hop() {
      hopped = performance.now();
    },
    nudge() {
      nudged = performance.now();
      sun?.push(NUDGE);
    },
    lean(to) {
      leans = to;
    },
    leave() {
      if (still) return Promise.resolve();
      return new Promise((over) => {
        left = { at: performance.now(), over };
      });
    },
    stop() {
      cancelAnimationFrame(loop);
      canvas.getContext("webgl2")?.getExtension("WEBGL_lose_context")?.loseContext();
    },
  };
}
