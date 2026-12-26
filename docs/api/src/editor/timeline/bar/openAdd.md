# src/editor/timeline/bar/openAdd.ts

Opens the add popup above the Add button.

## openAddFrom

```ts
export function openAddFrom(ui: LineUi): void
```

Finds the button by `.e-btn.add`, so the keyboard shortcut and other buttons open the popup in the same place. No time is passed, so adding happens at the playhead.
