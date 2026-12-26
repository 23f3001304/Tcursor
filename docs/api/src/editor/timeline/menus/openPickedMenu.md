# src/editor/timeline/menus/openPickedMenu.ts

Opens the menu of the picked block from the keyboard.

## openPickedMenu

```ts
export function openPickedMenu(line: Engine | null): void
```

It opens above the middle of the picked blocks. The time used is the playhead, held inside the first picked block. Nothing happens when no picked block is on screen.
