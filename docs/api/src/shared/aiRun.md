# src/shared/aiRun.ts

The wire shape of one AI Director v2 run - the TypeScript mirror of Rust `ai::plan::schema` (`AiRun`, `AiAsk`, `AiProposal`, `ProposalKind`, `NEW_ID`) and of `ai::error` (`AiError`). Shared by the IPC call that produces a run (`ipc.ts::aiPropose`, M4 Task 3) and the review sheet that shows it (`editor/director/review/`, M4 Task 4). Kept in its own file, rather than inside `ipc.ts` as the plan first placed it, so the two halves of the M4 plan could be built on disjoint trees by two agents (2026-09-15).

## AiProposalKind

```ts
export type AiProposalKind = "zoom" | "layout" | "spotlight" | "trim" | "cut" | "speed" | "text" | "blur" | "highlight" | "remove" | "change";
```

The proposal kinds on the wire, snake_case like Rust's `ProposalKind`. The last five come only as the answer to an ask. `remove` and `change` are about something already in the edit; their ops carry its real id.

## AiAsk

```ts
export interface AiAsk { text: string; at_ms: number; selected: string[] }
```

What the user typed, with what they meant by "here" (`at_ms`, the playhead on the document's clock) and by "this" (`selected`, ids of the picked items). A bare id works for zooms, layouts, effects, texts, cuts and speeds. A caption must be written `caption:<id>`, because captions and cuts both count `c0`, `c1`; the long form works for every kind.

## AiProposal

```ts
export interface AiProposal {
  id: string; kind: AiProposalKind; why: string; at_ms: number; dur_ms: number;
  rect: [number, number, number, number] | null; ops: EditOp[];
}
```

One proposed edit.

- `id` - `p0`, `p1`, ... in final order, removals first and then by time; what the sheet's skip set and preview refer to.
- `kind` / `why` - the row's icon and its one-line reason (`why` is at most 120 chars, one line).
- `at_ms` / `dur_ms` - the instant the preview scrubs to, and the span, on the OUTPUT clock.
- `rect` - the normalised region the model named, for the stage outline only; it never reaches `EditDoc` (a zoom stores its centre as `ZoomTarget::Fixed`, a spotlight its radius).
- `ops` - the `EditOp`s that realise it, applied in order; a follow-up op may carry `AI_NEW_ID`.

## AiRun

```ts
export interface AiRun { model: string; vision: boolean; frames: number; elapsed_ms: number; proposals: AiProposal[]; note?: string | null }
```

The whole answer, with what the sheet header says honestly: the model, whether it saw frames and how many, the elapsed time, and the proposals. An empty `proposals` is a real answer, not an error. `note` is one plain sentence, at most 200 characters, on what was not done and why. Rust always sends it, `null` when there is nothing to say; it is optional here so a run written by hand can leave it out.

## AI_NEW_ID

```ts
export const AI_NEW_ID = "$new";
```

The placeholder a follow-up op carries where the id of the region the previous op just created belongs (Rust `NEW_ID`). The apply step (M4 Task 5, `applyOps.ts`) substitutes the real id by set-difference over the lists of the doc after each add, the same set-difference the one-shot reveal used to find the pill it made.

## AiErrorKind

```ts
export type AiErrorKind = "offline" | "no_model" | "unreached" | "key" | "credit" | "stopped" | "failed";
```

`offline` and `no_model` mean there is no AI on this computer to ask. `unreached`, `key` and `credit` are about Claude: no connection, a problem with the key, or no credit. `stopped` means the user ended it. `failed` means it was asked and it did not work.

## AiError

```ts
export class AiError extends Error { readonly kind: AiErrorKind }
```

What `aiPropose` and `directorRun` reject with. `message` is written for the user: what happened and what to do. `String(e)` is the message alone, without the class name in front, so an existing `setError(String(e))` stays readable.

## toAiError

```ts
export function toAiError(e: unknown): AiError
```

The `{ kind, message }` object Rust rejects with, as an `AiError`. Anything else becomes `failed` with its own text.

## KINDS

The kinds as a list, to check one that comes in.
