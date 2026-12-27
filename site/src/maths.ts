export const clamp = (v: number, a = 0, b = 1): number => Math.max(a, Math.min(b, v));
export const mix = (a: number, b: number, t: number): number => a + (b - a) * t;
export const part = (v: number, a: number, b: number): number => clamp((v - a) / (b - a));
export const smooth = (v: number, a = 0, b = 1): number => {
  const t = part(v, a, b);
  return t * t * t * (t * (6 * t - 15) + 10);
};
export const $ = <T extends HTMLElement = HTMLElement>(id: string): T => document.getElementById(id) as T;
export const touch = matchMedia("(pointer: coarse)").matches;
export const still = matchMedia("(prefers-reduced-motion: reduce)").matches;

/**
 * The page without its scroll bar. `innerWidth` counts the bar too, and then drawings and page do not line up.
 * A phone hides its address bar while you scroll. `h` is the height with the bar and `tall` the one without,
 * and neither changes on the way, so nothing is measured or built again in the middle of a scroll.
 */
export const page = { w: 0, h: 0, tall: 0 };
const fits: (() => void)[] = [];
const high = (css: string): number => {
  const probe = document.createElement("i");
  probe.style.cssText = `position: fixed; visibility: hidden; height: ${css}`;
  document.documentElement.append(probe);
  const { offsetHeight } = probe;
  probe.remove();
  return offsetHeight || innerHeight;
};
export const fitPage = (): void => {
  const was = `${page.w} ${page.h} ${page.tall}`;
  page.w = document.documentElement.clientWidth;
  [page.h, page.tall] = touch ? [high("100svh"), high("100lvh")] : [innerHeight, innerHeight];
  if (was !== `${page.w} ${page.h} ${page.tall}`) for (const fit of fits) fit();
};
/** Calls `fit` when the page has a new size. */
export const onFit = (fit: () => void): void => void fits.push(fit);
addEventListener("resize", fitPage);
fitPage();

export interface Box {
  x: number;
  y: number;
  w: number;
  h: number;
}
export const boxOf = (el: Element): Box => {
  const { left, top, width, height } = el.getBoundingClientRect();
  return { x: left, y: top, w: width, h: height };
};

/** Shows a part of a scene: `p` from 0, gone, to 1, there; `y` moves it down in pixels. */
const shown = new WeakMap<HTMLElement, string>();
export const reveal = (el: HTMLElement, p: number, y = 0): void => {
  const now = p > 0.001 ? `${p} ${y}` : "";
  if (shown.get(el) === now) return;
  shown.set(el, now);
  el.style.opacity = `${p}`;
  el.style.transform = y ? `translateY(${y}px)` : "";
  el.style.visibility = p > 0.001 ? "visible" : "hidden";
};
