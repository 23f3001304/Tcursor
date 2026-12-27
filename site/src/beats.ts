/** Where everything is on the scroll, in screens from the top. The whole page is one pinned film. */
export const LOOK = 0.7;
export const LOOKS = 6;
export const AT = { start: 0, try: 1.1, edit: 2.3, block: 3.2, pick: 4.1, say: 5, looks: 6.2, facts: 10.9, end: 13.4 };
export const LAST = AT.end;

/** The scenes that are complete pictures. The scroll comes to rest on them. */
export const STOPS = [
  AT.start,
  AT.try,
  AT.edit,
  AT.block,
  AT.pick,
  AT.say,
  ...Array.from({ length: LOOKS }, (_, i) => AT.looks + i * LOOK),
  AT.facts,
  AT.end,
];

/** The blocks of the small timeline, and where a click on one goes. */
export const ACTS = [
  { id: "start", name: "Start", from: AT.start, to: AT.start },
  { id: "try", name: "Try", from: AT.try, to: AT.try },
  { id: "edit", name: "Edit", from: AT.edit, to: AT.edit },
  { id: "looks", name: "Effects", from: AT.looks, to: AT.looks },
  { id: "facts", name: "Facts", from: AT.facts, to: AT.facts },
  { id: "get", name: "Export", from: AT.facts + 0.5, to: AT.end },
];
