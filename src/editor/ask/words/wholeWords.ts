export type WholeJob = "tidy" | "zoomClicks" | "cutQuiet" | "captions";

const JOBS: readonly [WholeJob, RegExp][] = [
  ["tidy", /^(tidy|clean|polish)( (up|it|this|the|my|recording|video|take))*$/],
  ["zoomClicks", /^zoom( in)?( (on|at|to|where|when|whenever|every|each|all|my|the|i|time))* click(s|ed)?$/],
  [
    "cutQuiet",
    /^(cut|remove|delete|take out)( (out|all|every|any|the|my|of))* ((quiet|silent) (parts?|bits?|moments?|gaps?|pauses?)|silences?|silence|pauses|gaps|dead air)$/,
  ],
  ["captions", /^((write|add|make|create|generate)( (the|some|my))? )?(captions|subtitles)$/],
];

export function wholeWords(query: string): WholeJob | null {
  const said = query
    .toLowerCase()
    .replace(/[.,!?]+/g, " ")
    .replace(/\b(please|can you|could you)\b/g, " ")
    .trim()
    .replace(/\s+/g, " ");
  return JOBS.find(([, re]) => re.test(said))?.[0] ?? null;
}
