import type { AiStatus, DirectorPlan } from "../../../shared/ipc/director";

export const STATUS: AiStatus = {
  way: "key",
  model: "claude-opus-5-6",
  agreed: true,
  developer: false,
  key: true,
  models: [
    { id: "claude-opus-5-6", name: "Opus 5.6", say: "The best eye. Costs the most." },
    { id: "claude-haiku-5-5", name: "Haiku 5.5", say: "The cheapest, for tidying up." },
  ],
  mcp_line: 'claude mcp add tcursor -- "C:/tcursor.exe" mcp',
};

export const PLAN: DirectorPlan = {
  note: "Shorter, with a title.",
  steps: [
    {
      id: "s1",
      why: "Closer to the board you click",
      what: "1 zoom",
      at_ms: 4000,
      acts: [],
      blocks: [{ kind: "zoom", id: "z1", from: 4000, to: 8000, layer: 0, name: "2×" }],
    },
    {
      id: "s2",
      why: "A light over the title",
      what: "1 text, Shine",
      at_ms: 0,
      acts: [],
      blocks: [
        { kind: "text", id: "t1", from: 0, to: 3000, layer: 0, name: "Boards" },
        { kind: "look", id: "l1", from: 500, to: 2500, layer: 1, name: "Shine" },
      ],
    },
  ],
};
