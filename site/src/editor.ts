import { AT } from "./beats";
import { LONG } from "./demo";
import { $, type Box, mix, page, reveal, smooth, touch } from "./maths";
import type { Spot } from "./sea";

/** Places in the picture of the editor, in shares of it. The picture was taken at 1440 x 900. */
const PREVIEW = { x: 420.2 / 1440, y: 107.8 / 900, w: 702.8 / 1440, h: 394.5 / 900 };
const TRACK = { from: 156 / 1440, to: 1416 / 1440, top: 640 / 900 };
/** The picture is laid out this much larger than it is shown, so that a zoom never makes it soft. A phone has less memory. */
const SPARE = touch ? 1.4 : 2;
const FAINT = 0.004;

interface Pose {
  x: number;
  y: number;
  zoom: number;
}

/** The real editor around the live window. The page zooms into it as TCursor would. */
export class Editor {
  private readonly desk = $("desk");
  private readonly lines = [...$("edit-lines").children] as HTMLElement[];
  private readonly shade = $("edit-shade");
  private size = { w: 0, h: 0 };
  private poses: [number, Pose][] = [];
  private pose: Pose = { x: 0, y: 0, zoom: 1 };
  private clock = 0;
  /** How much of the editor is there around the window, from 0 to 1. */
  seen = 0;

  measure(from: Box, to: Box): void {
    const phone = page.w < 760;
    const w = phone ? page.w * 1.8 : Math.min(1240, page.w * 0.88, page.h * 1.24);
    this.size = { w, h: (w * 900) / 1440 };
    this.desk.style.width = `${w * SPARE}px`;
    this.desk.style.height = `${this.size.h * SPARE}px`;
    const at = (x: number, y: number, zoom: number): Pose => ({
      x: page.w / 2 - x * w * zoom,
      y: page.h * 0.37 - y * this.size.h * zoom,
      zoom,
    });
    const around = (box: Box): Pose => {
      const zoom = box.w / (PREVIEW.w * w);
      return { x: box.x - PREVIEW.x * w * zoom, y: box.y - PREVIEW.y * this.size.h * zoom, zoom };
    };
    this.poses = [
      [AT.try, around(from)],
      [AT.edit, { x: (page.w - w) / 2, y: (page.h - 72 - this.size.h) / 2, zoom: 1 }],
      [AT.block, phone ? at(0.46, 0.7, 1.1) : at(0.48, 0.66, 1.25)],
      [AT.pick, at(0.86, 0.3, 1.7)],
      [AT.say, at(0.24, 0.62, 1.9)],
      [AT.looks, around(to)],
    ];
  }

  draw(u: number, clock: number): void {
    this.clock = clock;
    const i = Math.max(
      0,
      this.poses.findLastIndex(([at]) => at <= u),
    );
    const [[a, from], [b, to]] = [this.poses[i], this.poses[Math.min(i + 1, this.poses.length - 1)]];
    const t = b > a ? smooth(u, a, b) : 0;
    this.pose = { x: mix(from.x, to.x, t), y: mix(from.y, to.y, t), zoom: mix(from.zoom, to.zoom, t) };
    this.seen = smooth(u, AT.try + 0.15, AT.try + 0.7) * (1 - smooth(u, AT.looks - 0.75, AT.looks - 0.3));
    const { x, y, zoom } = this.pose;
    this.desk.style.transform = `translate(${x}px, ${y}px) scale(${zoom / SPARE})`;
    // It is on the screen, too faint to see, a little before it is needed. So its first frame is not late.
    this.desk.style.opacity = `${Math.max(FAINT, this.seen)}`;
    this.desk.style.visibility = this.seen > 0 || (u > AT.try - 0.3 && u < AT.edit) ? "visible" : "hidden";
    if (this.seen) {
      $("head").style.transform = `translateX(${mix(TRACK.from, TRACK.to, clock / LONG) * this.size.w * SPARE}px)`;
      const now = `0:${clock.toFixed(1).padStart(4, "0")}`;
      if ($("now").textContent !== now) $("now").textContent = now;
    }
    this.lines.forEach((line, k) => {
      const off = u - [AT.block, AT.pick, AT.say][k];
      reveal(line, 1 - smooth(Math.abs(off), 0.16, 0.44), -off * 90);
    });
    this.shade.style.opacity = `${smooth(u, AT.edit + 0.2, AT.block - 0.1) * (1 - smooth(u, AT.say + 0.1, AT.say + 0.6))}`;
  }

  /** Where the live window is while the editor is around it. */
  window(): Box {
    const { x, y, zoom } = this.pose;
    const [w, h] = [this.size.w * zoom, this.size.h * zoom];
    return { x: x + PREVIEW.x * w, y: y + PREVIEW.y * h, w: PREVIEW.w * w, h: PREVIEW.h * h };
  }

  get radius(): number {
    return (10 / 1440) * this.size.w * this.pose.zoom;
  }

  private spot(x: number, y: number): Spot {
    const { zoom } = this.pose;
    return { x: this.pose.x + x * this.size.w * zoom, y: this.pose.y + y * this.size.h * zoom, r: 8 + 2 * zoom };
  }

  playhead = (): Spot => this.spot(mix(TRACK.from, TRACK.to, this.clock / LONG), TRACK.top);
  amount = (): Spot => this.spot(0.942, 0.131);
  ask = (): Spot => this.spot(0.084, 0.662);
}
