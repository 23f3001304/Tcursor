# src/shared/drop/files.ts

Files that are dragged from the desktop into the window.

## hasFiles

```ts
export const hasFiles = (e: Dragged): boolean
```

Whether files are dragged, and not something of the app.

## guardDrops

```ts
export function guardDrops(on: Window): void
```

Refuses files wherever nothing takes them. *Why:* the webview would open a dropped file in place of the whole app.

### Behaviours

- `never open in place of it`
- `are left to a place that takes them, and words are left alone`
