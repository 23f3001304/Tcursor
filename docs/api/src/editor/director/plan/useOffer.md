# src/editor/director/plan/useOffer.ts

The rows on offer.

## Offer

The rows, the plan behind them if a director made it, and whether it was waiting beside the project.

## useOffer

```ts
export function useOffer(goTo: (ms: number) => void)
```

- `setOffer` puts up new rows, all switched on, or takes them away.
- `flip` switches a row off or on.
- `look` goes to a row's time and outlines its area for 2.5 s.
- `hints` are the preview blocks of the rows that are on.
