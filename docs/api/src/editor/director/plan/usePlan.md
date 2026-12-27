# src/editor/director/plan/usePlan.ts

The life of a plan: ask, show the rows, look at one, keep or drop.

## Phase

```ts
export type Phase = "" | "asking" | "stopping" | "keeping";
```

## PlanIo

```ts
export interface PlanIo { folder; docRef; time; picks; letGo; enqueue; record; setDoc; bumpRev; goTo; sweep; tidy; say }
```

What the plan needs from the editor. It is read through a ref at call time, so the returned functions stay the same across renders.

## usePlan

```ts
export function usePlan(io: PlanIo)
```

- `ask(text)` sends the words, the playhead and the picks to the AI the user chose: the director (`run/find.md`), or `aiPropose` for the one on this computer. If something is missing first, nothing is sent and `needs` says what, with the words that were typed.
- `agree()` stores the user's yes and goes on with those words.
- `tidy()` builds rows from the clicks and the quiet parts without the AI.
- Every new request or `drop()` bumps a turn counter. An answer for an older turn is ignored, so a slow reply cannot replace a newer one.
- When nothing was found, `note` says so. When rows arrive, the picks are let go.
- `doing` holds the lines of a running director. `stop()` ends it. What it had ready still arrives, so the phase is `stopping` until then; other work is dropped at once.
- A plan left by the user's own Claude (`run/useWaiting.md`) is shown when nothing else is on offer. `drop()` removes its file too.
- `look(row)` goes to the row's time and outlines its area for 2.5 s.
- `keep()` runs as one queued job: a director's plan through `keepPlan`, other rows by applying their ops. Steps that no longer fit are told with `say`. Then the plan is gone. On failure the plan stays and `error` is set.
- `hints` are the preview blocks of the kept rows.

## Plan

```ts
export type Plan = ReturnType<typeof usePlan>;
```

### Used by

- `hooks/edits/useEditing.ts`, `ask/useAsk.ts`, `ask/box/cards/PlanCard.tsx`.
