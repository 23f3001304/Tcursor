# src/editor/panels/effects/gallery/stills.ts

Fetches and keeps the pictures on the effect cards.

## Stills

```ts
export class Stills {
  constructor(folder: string, atMs: number, load?: Load);
  get(look: string): string | undefined;
  subscribe(call: () => void): () => void;
  want(look: string): void;
  drop(look: string): void;
  again(): void;
}
```

Cards call `want` when they come into sight and `drop` when they leave. Pictures are drawn six at a time, one group after the other, so scrolling through all the effects never queues more than what is on screen. An effect several cards show is dropped only when the last of them has left.

A picture that could not be made is not asked for again until the page opens the next time (`again`).

## stillsFor

```ts
export function stillsFor(folder: string, atMs: number): Stills
```

The pictures of the open project. Another project replaces them, so only one set is ever in memory.

### Behaviours

`stills.test.ts`.
