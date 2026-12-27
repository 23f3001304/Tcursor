import "./stage/tide.css";
import { ACTS, AT, LAST, LOOK, LOOKS } from "./beats";
import { Demo } from "./demo";
import { Dot } from "./dot";
import { Editor } from "./editor";
import { Effects } from "./effects";
import { Ending } from "./ending";
import { Glide, LONG } from "./glide";
import { Hand } from "./hand";
import { $, boxOf, fitPage, mix, onFit, page, part, reveal, smooth, still, touch, type Box } from "./maths";
import { Rail } from "./rail";
import { Sea, type Scene, type Spot } from "./sea";
import { Stage } from "./stage/Stage";
import { Tide } from "./stage/tide";
import { Tape } from "./tape";
import { TryIt } from "./try";

const DAY = [0.12, 0.1, -0.27, -0.3, -0.46, -0.62];
const LOW = [-0.92, -0.79, -0.66, -0.49, -0.31, -0.13];
const DEEP = [-1.24, -1.08, -0.92, -0.72, -0.5, -0.28];
const WORDS_AT = 2.5;
const WARM = 0.5;
/** Where the visitor's own take ends and the demo of the editor begins. */
const HANDOVER = AT.try + 0.12;
const LAST_LOOK = AT.looks + (LOOKS - 1) * LOOK;

const root = document.documentElement;
$("film").style.height = `${(LAST * LONG + 1) * 100}vh`;
root.classList.add(touch ? "is-touch" : "has-rail");
fitPage();
const title = document.querySelector("h1")!;
const foot = document.querySelector<HTMLElement>("#start .foot")!;
const tryText = document.querySelector<HTMLElement>(".tryit .text")!;

const glide = new Glide();
const sea = new Sea($("far") as HTMLCanvasElement, $("near") as HTMLCanvasElement);
const dot = new Dot($("dot"));
const hand = new Hand($("hand"));
const tape = new Tape(glide);
const rail = new Rail(glide);
const tide = new Tide();
const others = [new Tide(false), new Tide(false), new Tide(false)];
const stage = new Stage($("window"), tide.el);
const tryIt = new TryIt(stage, tide);
const demo = new Demo([tide, ...others]);
const editor = new Editor();
const effects = new Effects(stage, others, (at) => glide.to(at));
const ending = new Ending();

let slots = { letter: { x: 0, y: 0, r: 0 }, trying: {} as Box, showing: {} as Box };
let opened = 0;
let opening = !still && sea.works && scrollY < 40;
let last = 0;
let mine = true;
let was = -1;
let calm = 0;

function measure(): void {
  title.style.transform = "";
  const o = boxOf($("o"));
  slots = { letter: { x: o.x + o.w / 2, y: o.y + o.h / 2, r: o.w / 2 }, trying: boxOf($("try-slot")), showing: boxOf($("fx-slot")) };
  editor.measure(slots.trying, slots.showing);
  ending.measure();
  glide.measure();
}

const lifts = (a: number[], b: number[], t: number): number[] => a.map((v, i) => mix(v, b[i], t));

/** The jobs of the dot, and when it has each of them. */
const JOBS: [number, () => Spot][] = [
  [AT.start, () => slots.letter],
  [AT.try, tryIt.spot],
  [AT.edit, editor.playhead],
  [AT.block, editor.playhead],
  [AT.pick, editor.amount],
  [AT.say, editor.ask],
  [AT.looks, effects.spot],
  [LAST_LOOK, effects.spot],
  [AT.facts, ending.spot],
  [ending.drops, ending.waiting],
];

/** While the letters sink the dot hops out of the water, and drops into the record button from up there. */
const HOP = 0.4;
function hop(u: number): { spot: Spot; loose: number } {
  const [from, to] = [slots.letter, tryIt.spot()];
  const top = from.y - from.r * 0.9;
  const y = u < HOP ? mix(from.y, top, smooth(u, 0.02, HOP)) : mix(top, to.y, smooth(u, HOP, AT.try));
  const spot = { x: mix(from.x, to.x, smooth(u, 0.2, AT.try)), y, r: mix(from.r, to.r, smooth(u, 0.02, 0.95)) };
  return { spot, loose: Math.sin(part(u, 0.02, AT.try) * Math.PI) };
}

/** How much of the dot the page draws. The rest is up to the sea, which can put it under water. They change over in the air. */
const ownDot = (u: number): number => smooth(u, HOP - 0.06, HOP + 0.06) * (1 - smooth(u, ending.drops - 0.14, ending.drops));

function along(u: number): { spot: Spot; loose: number } {
  if (u < AT.try) return hop(u);
  if (u >= ending.drops) return { spot: ending.falling(u), loose: 0.5 };
  const i = Math.max(
    0,
    JOBS.findLastIndex(([at]) => at <= u),
  );
  const next = JOBS[i + 1];
  const here = JOBS[i][1]();
  if (!next || next[1] === JOBS[i][1]) return { spot: here, loose: 0 };
  const there = next[1]();
  // It goes up or down first and then across, so it leaves a word without crossing it.
  const [from, all] = [JOBS[i][0], next[0] - JOBS[i][0]];
  const t = smooth(u, from + all * 0.15, next[0]);
  const down = smooth(u, from, from + all * 0.8);
  const arc = Math.sin(t * Math.PI) * Math.min(120, Math.hypot(there.x - here.x, there.y - here.y) * 0.18);
  return {
    spot: { x: mix(here.x, there.x, t), y: mix(here.y, there.y, down) - arc, r: mix(here.r, there.r, t) },
    loose: Math.sin(t * Math.PI),
  };
}

function sky(u: number, now: number): Scene {
  const { letter } = slots;
  const deep = lifts(LOW, DEEP, smooth(u, AT.say, AT.looks));
  const late = smooth(u, AT.facts, ending.sunk);
  return {
    ...(u >= ending.drops ? ending.scene(u, now) : { sun: null, dawn: 1 - smooth(u, 0.12, 0.95) }),
    lift: lifts(lifts(DAY, deep, smooth(u, 0.35, AT.try)), ending.lift, late),
    cradle:
      u < AT.edit
        ? { x: letter.x, y: letter.y + letter.r * 0.94, deep: 1 - smooth(u, 0.4, AT.try) }
        : { x: ending.waiting().x, y: ending.water, deep: late },
  };
}

/** How far below its place the window still is. */
const rise = (u: number): number => (1 - smooth(u, 0.35, AT.try)) * (page.tall * 1.05 - slots.trying.y);

/** The words of the first scenes. The big letters sink into the sea. */
function words(u: number): void {
  const sunk = smooth(u, 0, 0.8);
  title.style.transform = `translateY(${sunk * page.h * 0.5}px)`;
  title.style.visibility = u < 0.8 ? "visible" : "hidden";
  if (!root.classList.contains("is-loading")) reveal(foot, 1 - part(u, 0.06, 0.26), u * 120);
  const into = smooth(u, 0.7, 1.06);
  const out = smooth(u, AT.try + 0.08, AT.try + 0.4);
  reveal(tryText, into * (1 - out), (1 - into) * 40 - out * 40);
  // The recorder hangs under the window, so the two come up as one piece.
  reveal($("deck"), u < 0.3 ? 0 : 1 - out, rise(u) + out * 40);
}

function windowAt(u: number, dt: number): void {
  if (mine !== u < HANDOVER) {
    mine = !mine;
    if (mine) tryIt.back();
    else {
      tryIt.leave();
      demo.restart();
    }
  }
  if (u > LAST_LOOK + 1.2 || u < 0.2) {
    stage.place({ ...slots.trying, y: page.tall * 2 }, 24, 0);
    effects.hide();
    return;
  }
  const drop = smooth(u, LAST_LOOK + 0.12, LAST_LOOK + 0.85) * (page.tall * 1.12 - slots.showing.y);
  const slot = { ...slots.showing, y: slots.showing.y + drop };
  if (!mine) demo.tick(still ? 0 : dt);
  const view = mine ? tryIt.view(dt, Math.abs(u - AT.try) < 0.02, u > AT.try + 0.04) : demo.view();
  const swap = smooth(Math.abs(u - HANDOVER), 0.01, 0.07);
  if (view.cursor && u > AT.try + 0.03) view.cursor.seen = swap;
  const shown = effects.draw(u, dt, demo, view, slot);
  const box = u <= AT.try ? { ...slots.trying, y: slots.trying.y + rise(u) } : u < AT.looks ? editor.window() : effects.frame(slot);
  stage.place(box, mix(24, editor.radius, editor.seen), 1, 1 - editor.seen);
  stage.host.inert = !mine;
  stage.draw(shown);
}

function frame(now: number): void {
  requestAnimationFrame(frame);
  const dt = Math.min(0.05, (now - last) / 1000);
  last = now;
  glide.tick(dt);
  hand.tick(dt);
  const u = glide.at;
  // Everything the page is asked for comes first and everything that changes it after that.
  tryIt.look(u < AT.edit);
  effects.look(u > AT.say && u < AT.facts);
  ending.look(u);
  calm = Math.abs(u - was) < 1e-4 ? calm + dt : 0;
  was = u;
  tape.show(u);
  rail.show(u, dt);
  if (opening) {
    const t = (now - opened) / 1000;
    if (t > WARM && root.classList.contains("is-warming")) {
      root.classList.remove("is-warming");
      editor.draw(0, 0);
    }
    if (t > WORDS_AT) root.classList.remove("is-loading");
    opening = !sea.open(t, { ...sky(0, now), sun: slots.letter }, dt) && u < 0.05;
    if (opening) return;
  }
  if (root.classList.length) root.classList.remove("is-loading", "is-warming");
  words(u);
  editor.draw(Math.min(u, AT.looks), demo.clock);
  windowAt(u, dt);
  ending.words(u);
  const scene = sky(u, now);
  const { spot, loose } = along(u);
  const risen = u >= ending.sunk;
  if (!sea.works) dot.to(scene.sun ?? spot, dt, loose);
  else if (risen) dot.forget();
  else dot.to(spot, dt, loose);
  const own = sea.works ? ownDot(u) : 1;
  if (!risen || !sea.works) dot.show(own);
  if (!risen && own < 1) scene.sun = dot.ball;
  if (!risen) scene.halo = (scene.halo ?? 1) * (1 - own);
  sea.draw(scene, dt, calm > 0.4 && (scene.ripple ?? -1) < 0);
}

if (!sea.works) root.classList.add("flat");
if (touch) {
  $("try-title").textContent = "Try it with your finger";
  $("try-words").textContent = "Press the dot. You have six seconds to move around in this little app and tap things.";
}
const asked = () => ACTS.find((act) => `#${act.id}` === location.hash);
onFit(measure);
addEventListener("hashchange", () => {
  const act = asked();
  if (act) glide.to(act.to);
});
document.fonts.ready.then(() => {
  measure();
  const act = asked();
  if (act) glide.to(act.to, true);
  words(0);
  ending.words(0);
  effects.hide();
  editor.draw(AT.edit, 0);
  if (opening) root.classList.add("is-warming");
  opened = last = performance.now();
  requestAnimationFrame(frame);
});
