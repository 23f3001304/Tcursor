# src/hud/demo/useDemo.ts

The state behind the demo page.

## Wish

```ts
export interface Wish { at: string; window: boolean; show: string; tall: boolean; steps: DemoStep[] }
```

What the person has entered. It is kept while TCursor runs, so going back or into the editor loses nothing.

## useDemo

```ts
export function useDemo(onDone: (folder: string) => Promise<void>): {
  wish: Wish; change: (patch: Partial<Wish>) => void; doing: "plan" | "film" | null; now: DemoNow;
  stop: DemoStop | null; ready: { eyes: boolean; open: boolean }; plan: () => Promise<void>;
  film: () => Promise<void>; allow: () => Promise<void>; halt: () => void; open: () => Promise<void>; close: () => void;
}
```

- One job at a time. Leaving the page stops it.
- `stop` is why the last job ended, and goes away with the next change. Stopping it oneself is not a trouble.
- `film` never sends what the steps type. `allow` does, for this one film, after `stop.ask`.
- `ready.eyes` says whether the local model is there, `ready.open` whether the browser window for the person is open.

### Used by

- `src/hud/demo/DemoPage.tsx`.
