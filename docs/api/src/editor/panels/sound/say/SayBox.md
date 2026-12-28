# src/editor/panels/sound/say/SayBox.tsx

"Say this" on the page Sound.

## WINDOWS

```tsx
export const WINDOWS = "Windows";
```

The name of the speaker that is there without setting anything up.

## SayBox

```tsx
export function SayBox({ p, trials }: { p: ShellProps; trials: Trials })
```

A text field, the voices, and the pace. Each paragraph becomes a block at the playhead. With the voices of Windows it says that better ones exist and leads to the settings.
