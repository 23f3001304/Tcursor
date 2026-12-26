# src/hud/settings/useHudSettings.ts

The saved settings, and the theme that follows from them.

## useHudSettings

```ts
export function useHudSettings(): { settings: Settings | null; save: (next: Settings) => void; reload: () => void }
```

- `settings` is `null` until the first read.
- `save` shows the change at once and writes it after.
- `reload` reads again; opening Settings does, because the editor can change the defaults too.
- The theme and accent are applied here, and again when Windows switches between light and dark.

### Used by

- `src/hud/Hud.tsx`.
