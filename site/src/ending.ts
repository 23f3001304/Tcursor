import { AT } from "./beats";
import { $, boxOf, mix, page, part, reveal, smooth, type Box } from "./maths";
import type { Scene, Spot } from "./sea";

const END = [0.1, 0.16, 0.06, -0.06, -0.42, -0.62];

const tall = (): boolean => page.h > page.w;
const risen = (): Spot => ({
  x: page.w * (tall() ? 0.5 : 0.71),
  y: page.h * (tall() ? 0.3 : 0.36),
  r: Math.min(page.w * 0.34, page.h * 0.3),
});

/** The export: the dot drops into the sea and comes up as the sun, percent by percent. */
export class Ending {
  private readonly facts = [...$("facts").querySelectorAll<HTMLElement>(".facts > div")];
  private readonly number = $("count");
  private readonly percent = $("percent");
  private readonly status = $("status");
  private readonly title = $("final");
  private readonly take = $("take");
  private readonly piles = [...$("get").querySelectorAll<HTMLElement>(".pile")];
  private readonly links = document.querySelector("footer")!;
  private heights = [0, 0];
  private row: Box | null = null;
  private splashed = -1;
  private under = false;

  /** From when the canvas draws the dot, because it goes under water. */
  readonly drops = AT.facts + 0.3;
  readonly sunk = this.drops + 0.22;
  readonly lift = END;

  /** Where the dot waits, high over the sea. */
  waiting = (): Spot => ({ x: risen().x, y: page.h * 0.18, r: 20 });

  spot = (): Spot => {
    const { x, y, h } = (this.row ??= boxOf(this.facts[0].firstElementChild!));
    const r = Math.max(6, Math.min(14, h * 0.17));
    return { x: x - r * 1.9, y: y + h * 0.56, r };
  };

  measure(): void {
    this.heights = this.piles.map((el) => el.offsetHeight);
  }

  /** Reads the page before anything on it is changed, so that it is laid out only once for each picture. */
  look(u: number): void {
    this.row = u > AT.facts - 1 && u < this.sunk ? boxOf(this.facts[0].firstElementChild!) : null;
  }

  /** The words of the last two scenes. */
  words(u: number): void {
    const e = part(u, AT.facts, AT.end);
    this.facts.forEach((row, i) => {
      const into = smooth(u, AT.facts - 0.8 + i * 0.07, AT.facts - 0.4 + i * 0.07);
      const out = smooth(e, 0.01 + i * 0.012, 0.09 + i * 0.012);
      reveal(row, into * (1 - out), (1 - into) * 70 - out * 70);
    });
    const done = part(e, 0.24, 0.76);
    const count = `${Math.round(done * 100)}`;
    if (this.percent.textContent !== count) this.percent.textContent = count;
    const state = done < 1 ? "Exporting" : "Done";
    if (this.status.textContent !== state) this.status.textContent = state;
    // One roller: the number leaves at the top while the last words follow it from below, in the same frame.
    const came = smooth(e, 0.14, 0.24);
    const roll = smooth(e, 0.79, 0.95);
    const late = smooth(e, 0.82, 0.98);
    const [left, right] = this.heights;
    reveal(this.number, came * (roll < 1 ? 1 : 0), (1 - came) * 60 - roll * left);
    reveal(this.title, roll > 0 ? 1 : 0, (1 - roll) * left);
    reveal(this.status, came * (late < 1 ? 1 : 0), (1 - came) * 60 - late * right);
    reveal(this.take, late > 0 ? 1 : 0, (1 - late) * right);
    reveal(this.links, smooth(e, 0.86, 1), (1 - smooth(e, 0.86, 1)) * 24);
  }

  /** The dot on its way down into the sea. */
  falling(u: number): Spot {
    const from = this.waiting();
    return { ...from, y: mix(from.y, this.water + 90, part(u, this.drops, this.sunk) ** 2) };
  }

  /** The water under the sun, in pixels from the top. */
  get water(): number {
    const home = risen();
    return home.y + home.r * 0.82;
  }

  /** From the splash on. The sun is only there once the dot is under water. */
  scene(u: number, now: number): Pick<Scene, "sun" | "halo" | "dawn" | "splash" | "splashAt" | "ripple"> {
    const home = risen();
    const { water } = this;
    const drop = part(u, this.drops, this.sunk);
    const done = part(part(u, AT.facts, AT.end), 0.24, 0.76);
    if (drop > 0.72 && !this.under) this.splashed = now;
    this.under = drop > 0.72;
    const age = this.splashed < 0 ? 9 : (now - this.splashed) / 1000;
    return {
      sun: drop < 1 ? null : { ...home, y: mix(water + home.r * 1.05, home.y, done) },
      halo: drop < 1 ? 1 - smooth(drop, 0.55, 1) : smooth(done, 0, 0.14),
      dawn: smooth(done, 0.05, 1),
      splash: age < 1.1 ? age : -1,
      splashAt: water,
      ripple: age < 4 ? age : -1,
    };
  }
}
