type Seen = (seen: boolean) => void;

const calls = new WeakMap<Element, Seen>();
let watcher: IntersectionObserver | null = null;

export function inSight(el: Element, call: Seen): () => void {
  if (typeof IntersectionObserver === "undefined") {
    call(true);
    return () => {};
  }
  watcher ??= new IntersectionObserver((all) => all.forEach((e) => calls.get(e.target)?.(e.isIntersecting)));
  calls.set(el, call);
  watcher.observe(el);
  return () => watcher?.unobserve(el);
}
