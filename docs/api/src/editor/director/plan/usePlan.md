# src/editor/director/plan/usePlan.ts

The life of a plan: ask, show the rows, look at one, keep or drop.

## Phase

```ts
export type Phase = "" | "asking" | "keeping";
```

## PlanIo

```ts
export interface PlanIo { folder; docRef; time; picks; letGo; enqueue; record; setDoc; bumpRev; goTo; sweep; tidy }
```

What the plan needs from the editor. It is read through a ref at call time, so the returned functions stay the same across renders.

## usePlan

```ts
export function usePlan(io: PlanIo)
```

- `ask(text)` sends the words, the playhead and the picks to `aiPropose`. `tidy()` builds rows from the clicks and the quiet parts without the AI.
- Every new request or `drop()` bumps a turn counter. An answer for an older turn is ignored, so a slow reply cannot replace a newer one.
- When nothing was found, `note` says so. When rows arrive, the picks are let go.
- `look(row)` goes to the row's time and outlines its area for 2.5 s.
- `keep()` applies the ops of the kept rows inside one queued job, then drops the plan. On failure the plan stays and `error` is set.
- `hints` are the preview blocks of the kept rows.

## Plan

```ts
export type Plan = ReturnType<typeof usePlan>;
```

### Used by

- `hooks/edits/useEditing.ts`, `ask/useAsk.ts`, `ask/box/PlanCard.tsx`.
