# src/hud/settings/SettingsPage.tsx

Settings, as one page with five tabs. These are the defaults a new recording starts with; the editor changes one recording.

## TabProps

```ts
export interface TabProps { settings: Settings; set: (patch: Partial<Settings>) => void }
```

What every tab gets. `set` merges the patch and saves at once; there is no Save button.

## SettingsPage

```ts
export function SettingsPage({ settings, onSave, compat, onCompat, paper }: {
  settings: Settings; onSave: (next: Settings) => void;
  compat: boolean; onCompat: (on: boolean) => void; paper: string;
}): JSX.Element
```

General, Zoom, Cursor, Layout, Keys. The controls and their styles are the editor's own, so a slider here is the same
slider as there. A new tab starts at its top.

### Used by

- `src/hud/Hud.tsx`.
