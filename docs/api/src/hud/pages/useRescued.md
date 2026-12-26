# src/hud/pages/useRescued.ts

Tells the user about a recording that was cut off and saved.

## useRescued

```ts
export function useRescued(open: (folder: string) => void, showAll: () => void): { note: Said | null; clear: () => void }
```

Asks once when the recorder opens (`recoverTakes`). `note` is what `IdleCard` shows, with an Open button: it opens the recording, or the list of recordings when there are several. `null` after an ordinary start, and once it was opened or put away. *Why there is no check that the component is still there:* the answer comes only once, so a remount must not throw it away.

### Used by

- `src/hud/Hud.tsx` - shown only while there is no problem to report.
