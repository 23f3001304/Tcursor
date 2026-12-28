(() => {
  if (window.__tree) return;
  const roots = (of = document, out = []) => { out.push(of); for (const e of of.querySelectorAll("*")) if (e.shadowRoot) roots(e.shadowRoot, out); return out; };
  const known = new Map(), numbers = new WeakMap(); let last = 0;
  const number = (e) => { let n = numbers.get(e); if (!n) { n = ++last; numbers.set(e, n); known.set(n, new WeakRef(e)); } return n; };
  const el = (n) => { const e = known.get(n)?.deref(); return e?.isConnected ? e : null; };
  const short = (t, n = 90) => (t || "").replace(/\s+/g, " ").trim().slice(0, n);
  const shown = (e) => e.checkVisibility({ opacityProperty: true, visibilityProperty: true });
  const up = (e) => e.assignedSlot || e.parentElement || (e.getRootNode().host ?? null);
  const near = (e, test) => { for (let x = e; x; x = up(x)) if (test(x)) return x; return null; };
  const FIELD = "input:not([type=button],[type=submit],[type=reset],[type=image],[type=checkbox],[type=radio],[type=hidden]),textarea,select,[contenteditable=''],[contenteditable=true],[contenteditable=plaintext-only],[role=textbox],[role=searchbox],[role=combobox]";
  const CHECK = "input[type=checkbox],input[type=radio],[role=checkbox],[role=radio],[role=switch],[role=menuitemcheckbox],[role=menuitemradio],[role=option]";
  const BUTTON = "button,summary,input[type=button],input[type=submit],input[type=reset],input[type=image],[role=button],[role=tab],[role=menuitem],[role=treeitem],[onclick]";
  const PICTURE = "img,video,canvas,[role=img]", PART = "article,section,figure,table,form,dialog,[role=dialog],[role=region],[role=list],[role=row]";
  const sort = (e) => e.matches(FIELD) ? "field" : e.matches(CHECK) ? "check" : e.matches(BUTTON) ? "button" : e.matches("a[href],[role=link]") ? "link"
    : e.matches("h1,h2,h3,h4,h5,h6,[role=heading]") ? "heading" : e.matches(PICTURE) || (e.localName === "svg" && !e.parentElement?.closest("svg")) ? "picture" : e.matches(PART) ? "part" : "";
  const labels = (e) => [...(e.labels || [])].map((l) => l.innerText).join(" ");
  const named = (e) => {
    const by = (e.getAttribute("aria-labelledby") || "").split(/\s+/).map((id) => id && e.getRootNode().getElementById?.(id)?.innerText).filter(Boolean).join(" ");
    const own = by || e.getAttribute("aria-label") || labels(e) || e.getAttribute("alt") || (/^(button|submit|reset)$/.test(e.type) && e.localName === "input" ? e.value : "");
    if (own) return short(own);
    if (e.matches(FIELD)) return short(e.getAttribute("placeholder") || e.getAttribute("title") || e.name);
    if (e.matches(PART)) return short(e.querySelector("h1,h2,h3,h4,h5,h6,legend,caption,figcaption")?.innerText || e.innerText, 60);
    return short(e.innerText || e.getAttribute("title") || e.querySelector?.("[aria-label],[alt],title")?.getAttribute?.("aria-label") || e.querySelector?.("img[alt]")?.alt || e.querySelector?.("title")?.textContent);
  };
  const called = (e) => short([labels(e), e.getAttribute("aria-label"), e.getAttribute("placeholder"), e.getAttribute("title"), (e.name || "").replace(/([a-z])([A-Z])/g, "$1 $2"), (e.id || "").replace(/([a-z])([A-Z])/g, "$1 $2")].filter(Boolean).join(" | "), 300);
  const SENDS = "button:not([type=button],[type=reset]),input[type=submit],input[type=image]";
  // A message box without a form still has its button beside it.
  const beside = (e) => {
    const r = e.getBoundingClientRect(), sends = /\b(send|post|publish|reply|submit|senden|envoyer|enviar)\b/i;
    for (const root of roots()) for (const b of root.querySelectorAll("button,[role=button]")) {
      const q = b.getBoundingClientRect(), n = named(b);
      if (sends.test(n) && shown(b) && q.left < r.right + 120 && q.right > r.left - 120 && q.top < r.bottom + 120 && q.bottom > r.top - 120) return n;
    }
    return "";
  };
  const formed = (e) => {
    const f = e.form || near(e, (x) => x.localName === "form" || x.matches("dialog,[role=dialog]"));
    const asks = (s) => !!f && [...f.querySelectorAll(s)].some(shown);
    const button = (f && f.localName === "form" && named(f.querySelector(SENDS) || f)) || (e.matches("textarea,[contenteditable],[role=textbox]") ? beside(e) : "");
    if (!f && !button) return null;
    return { secret: asks("input[type=password],input[autocomplete*=password],input[autocomplete^=cc-],input[autocomplete=one-time-code]"), mail: asks("input[type=email],input[type=tel],input[autocomplete*=email],input[autocomplete*=tel]"), button };
  };
  const box = (e) => { const r = e.getBoundingClientRect(); return [r.left, r.top, r.width, r.height].map((v) => Math.round(v * 10) / 10); };
  const about = (e, s) => {
    const field = s === "field", link = s === "link" || (s === "button" && e.closest("a[href]"));
    return {
      id: number(e), name: named(e), sort: s, at: box(e), leads: link ? (e.closest("a[href]")?.getAttribute("href") || "").slice(0, 300) : "",
      field: field || e.type === "file" ? { sort: e.localName === "input" ? e.type : e.localName, auto: e.getAttribute("autocomplete") || "", called: called(e), holds: short(e.value ?? e.innerText, 400) } : null,
      form: s === "field" || s === "button" || s === "check" ? formed(e) : null, sends: e.matches(SENDS) && !!e.form, pointer: getComputedStyle(e).cursor,
    };
  };
  // Things that only show by their pointer that they can be pressed: the outermost one with it.
  const pressed = (e) => getComputedStyle(e).cursor === "pointer" && !(up(e) && getComputedStyle(up(e)).cursor === "pointer");
  // A line of text is one thing, also when every word of it stands in an element of its own.
  const inline = (e) => getComputedStyle(e).display.startsWith("inline");
  const says = (n) => n.nodeType === 3 ? n.data.trim().length > 1 : n.nodeType === 1 && !sort(n) && !n.querySelector(`${BUTTON},${FIELD},a`) && !!n.textContent.trim();
  const line = (e) => !inline(e) && [...e.children].every(inline) && [...e.childNodes].some(says);
  const written = (e) => line(e) || ([...e.childNodes].some((n) => n.nodeType === 3 && says(n)) && !(inline(e) && line(near(up(e), (x) => !inline(x)) || e)));
  const walk = (root, out) => {
    for (const e of root.querySelectorAll("*")) {
      if (out.length >= 1500) return;
      const r = e.getBoundingClientRect(); if (r.width < 4 || r.height < 4 || !shown(e)) continue;
      const inside = up(e) && near(up(e), (x) => /^(button|link|check)$/.test(sort(x)));
      const s = sort(e) || (pressed(e) ? "button" : "");
      if (s && !(inside && s !== "field")) out.push(about(e, s));
      else if (!s && !inside && written(e)) out.push({ ...about(e, "words"), name: short(e.innerText, 600) });
    }
  };
  const top = (x, y) => { let e = document.elementFromPoint(x, y); while (e?.shadowRoot) { const i = e.shadowRoot.elementFromPoint(x, y); if (!i || i === e) break; e = i; } return e; };
  window.__tree = {
    all() { const out = []; for (const r of roots()) walk(r, out); return out; },
    // What is really on top at a point: the thing itself, or what lies over it.
    under(x, y) {
      const e = top(x, y); if (!e) return null;
      const t = near(e, (n) => /^(field|check|button|link)$/.test(sort(n)) || pressed(n)) || near(e, (n) => sort(n)) || e;
      return about(t, sort(t) || (pressed(t) ? "button" : "words"));
    },
    one(id) { const e = el(id); return e ? about(e, sort(e) || (pressed(e) ? "button" : "words")) : null; },
    over(id, x, y) { const e = el(id), t = top(x, y); return !!e && !!t && (e === t || e.contains(t) || near(t, (n) => n === e) !== null || [...(e.labels || [])].some((l) => l.contains(t))); },
    focus() { let e = document.activeElement; while (e?.shadowRoot?.activeElement) e = e.shadowRoot.activeElement; return e && e !== document.body ? about(e, sort(e) || "words") : null; },
    scroller(id) {
      const e = el(id), s = e && near(up(e), (n) => n !== document.scrollingElement && n !== document.body && /auto|scroll/.test(getComputedStyle(n).overflowY) && n.scrollHeight > n.clientHeight + 4);
      return s ? box(s) : null;
    },
    words: () => short(document.body?.innerText, 1600),
  };
})();
