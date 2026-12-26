# src/hud/home/RecordButton.tsx

The one big button of the card.

## RecordButton

```ts
export function RecordButton({ exporting, onClick }: { exporting: number | null; onClick: () => void }): JSX.Element
```

Record, or, while an export runs, a bar that fills, says how far it is and can cancel it (`cancelExport`).

### Used by

- `src/hud/home/HomePage.tsx`.
