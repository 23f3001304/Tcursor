// The page's time, held by TCursor: it only moves on with __clock.step.
(() => {
  if (window.__clock) return;
  const real = { Date, now: performance.now.bind(performance) }, began = Date.now();
  // Asking for the time again and again moves it a little, for pages that wait in a loop.
  let now = 0, asked = 0, last = real.now(), next = 0, frames = [], stirred = true;
  const timers = new Map(), glides = new Map(), roots = [document];
  const time = () => now + (asked += 0.001);
  performance.now = time;
  const Held = function (...a) {
    if (!new.target) return new real.Date(began + time()).toString();
    return Reflect.construct(real.Date, a.length ? a : [began + time()], new.target);
  };
  Object.setPrototypeOf(Held, real.Date);
  Held.prototype = real.Date.prototype;
  Held.prototype.constructor = Held;
  Held.now = () => Math.floor(began + time());
  window.Date = Held;
  Object.defineProperty(Event.prototype, "timeStamp", { get: () => now, configurable: true });

  window.requestAnimationFrame = window.webkitRequestAnimationFrame = (f) => (frames.push([++next, f]), next);
  window.cancelAnimationFrame = window.webkitCancelAnimationFrame = (id) => { frames = frames.map((f) => (f[0] === id ? [id, () => {}] : f)); };
  const later = (again) => (f, ms = 0, ...a) => {
    ms = Math.max(+ms || 0, again ? 4 : 0);
    timers.set(++next, { f, a, at: now + ms, every: again ? ms : 0 });
    return next;
  };
  window.setTimeout = later(false);
  window.setInterval = later(true);
  window.clearTimeout = window.clearInterval = (id) => { timers.delete(+id); };
  const run = (f, a) => { try { typeof f === "function" ? f.apply(window, a) : (0, eval)(f); } catch (e) { reportError(e); } };

  // The blinking of the line in a field is ours, and nothing to wait for.
  const ours = (m) => m.target === document.documentElement && m.attributeName === "class" && (m.oldValue || "").replace("tc-dark", "").trim() === m.target.className.replace("tc-dark", "").trim();
  const watch = (of) => new MutationObserver((all) => { if (!all.every(ours)) stirred = true; }).observe(of, { subtree: true, childList: true, attributes: true, attributeOldValue: true, characterData: true });
  watch(document);
  const attach = Element.prototype.attachShadow;
  Element.prototype.attachShadow = function (how) { const r = attach.call(this, how); roots.push(r); watch(r); return r; };
  addEventListener("scroll", () => { stirred = true; }, { capture: true, passive: true });
  addEventListener("load", () => { stirred = true; }, { capture: true });

  // Soft scrolling runs on the browser's own time, so it is done here instead.
  const held = (e) => [e.scrollLeft, e.scrollTop];
  const jump = (e, x, y) => native.to.call(e, { left: x, top: y, behavior: "instant" });
  const native = { to: Element.prototype.scrollTo };
  const soft = (of, names, scroller) => names.forEach((name) => {
    const own = of[name];
    of[name] = function (...a) {
      const at = scroller(this), how = typeof a[0] === "object" && a[0] ? a[0] : null;
      const wants = how?.behavior ?? "auto";
      if (wants !== "smooth" && (wants === "instant" || getComputedStyle(at).scrollBehavior !== "smooth")) return own.apply(this, a);
      const all = []; for (let e = at; e; e = e.parentElement) all.push([e, held(e)]);
      const plain = name === "scrollIntoView" ? [{ ...(how || { block: a[0] === false ? "end" : "start" }), behavior: "instant" }] : [{ ...(how || { left: a[0], top: a[1] }), behavior: "instant" }];
      own.apply(this, plain);
      for (const [e, from] of all) {
        const to = held(e), far = Math.hypot(to[0] - from[0], to[1] - from[1]);
        if (far < 1) continue;
        jump(e, ...from); glides.set(e, { from, to, t: 0, long: Math.min(420 + far * 0.35, 1100) });
      }
    };
  });
  const page = () => document.scrollingElement || document.documentElement;
  soft(window, ["scrollTo", "scroll", "scrollBy"], page);
  soft(Element.prototype, ["scrollTo", "scroll", "scrollBy"], (e) => e);
  soft(Element.prototype, ["scrollIntoView"], (e) => e.parentElement || page());
  const glide = (dt) => {
    for (const [e, g] of glides) {
      g.t = Math.min(g.t + dt / g.long, 1);
      const k = g.t < 0.5 ? 4 * g.t ** 3 : 1 - (2 - 2 * g.t) ** 3 / 2;
      jump(e, g.from[0] + (g.to[0] - g.from[0]) * k, g.from[1] + (g.to[1] - g.from[1]) * k);
      if (g.t >= 1) glides.delete(e);
    }
  };

  // Everything stays in this one page.
  window.open = (to) => { if (to) location.assign(to); return null; };
  window.print = () => {};
  addEventListener("click", (e) => {
    const a = e.composedPath().find((n) => n.localName === "a" && n.href);
    if (!a) return;
    if (a.target && a.target !== "_self") a.target = "_self";
    const here = a.hash && a.href.split("#")[0] === location.href.split("#")[0];
    const to = here && document.getElementById(decodeURIComponent(a.hash.slice(1)));
    if (to && getComputedStyle(page()).scrollBehavior === "smooth" && !e.defaultPrevented) { e.preventDefault(); history.pushState(null, "", a.hash); to.scrollIntoView(); }
  });

  window.__clock = {
    // Lets `dt` ms pass. Says whether the picture may have changed, and whether something is still under way.
    step(dt) {
      const to = now + dt; asked = 0;
      let moved = stirred; stirred = false;
      for (let n = 0; n < 5000; n++) {
        let id = 0, first = null;
        for (const [k, t] of timers) if (t.at <= to && (!first || t.at < first.at)) { id = k; first = t; }
        if (!first) break;
        now = Math.max(now, first.at);
        if (first.every) first.at = now + first.every; else timers.delete(id);
        run(first.f, first.a);
      }
      now = to;
      const mine = frames; frames = [];
      for (const [, f] of mine) run(f, [now]);
      let busy = moved || stirred || glides.size > 0, alive = mine.length > 0;
      glide(dt);
      for (const r of roots) for (const a of r.getAnimations()) {
        if (a.playState !== "running" || a.timeline !== document.timeline) continue;
        a.currentTime = (a.currentTime ?? 0) + dt; alive = true;
        if (a.effect?.getComputedTiming().endTime < 1e7) busy = true;
      }
      const took = Math.max(real.now() - last, 1); last = real.now();
      for (const v of document.querySelectorAll("video")) if (!v.paused && !v.ended) { v.playbackRate = Math.min(Math.max(dt / took, 0.07), 1); alive = true; }
      for (let i = 0; i < window.frames.length; i++) try { if (window.frames[i].__clock?.step(dt)[0]) alive = true; } catch {}
      return [busy || alive || stirred, busy || stirred];
    },
    now: () => now,
  };
})();
